//! Sidecar tests for the shared guest check child-home rule.

use super::{
    check_home_named,
    check_home_named_in_pairs,
    ensure_check_home,
    guest_child_environment,
    guest_child_environment_from_pairs,
    home_from_passwd_text,
    process_home_directory,
    resolve_guest_home,
};
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

fn temp_folder(name: &str) -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _name: &str = name;
    return tempfile::tempdir_in(parent.as_path()).expect("temp folder");
}

fn environment_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in pairs {
        environment.insert((*name).to_owned(), (*value).to_owned());
    }
    return environment;
}

fn pairs_of(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut inherited: Vec<(String, String)> = Vec::new();
    for (name, value) in pairs {
        inherited.push(((*name).to_owned(), (*value).to_owned()));
    }
    return inherited;
}

#[test]
fn check_home_named_answers_absent_empty_and_named_values() {
    let absent: BTreeMap<String, String> = BTreeMap::new();
    assert_eq!(check_home_named(&absent), None);
    let empty: BTreeMap<String, String> = environment_of(&[("CHECK_HOME", "")]);
    assert_eq!(check_home_named(&empty), None);
    let named: BTreeMap<String, String> = environment_of(&[("CHECK_HOME", "/a/check")]);
    assert_eq!(check_home_named(&named), Some(String::from("/a/check")));
    let pairs_absent: Vec<(String, String)> = Vec::new();
    assert_eq!(check_home_named_in_pairs(pairs_absent.as_slice()), None);
    let pairs_empty: Vec<(String, String)> = pairs_of(&[("CHECK_HOME", "")]);
    assert_eq!(check_home_named_in_pairs(pairs_empty.as_slice()), None);
    let pairs_named: Vec<(String, String)> = pairs_of(&[("CHECK_HOME", "/a/check")]);
    assert_eq!(
        check_home_named_in_pairs(pairs_named.as_slice()),
        Some(String::from("/a/check"))
    );
}

#[test]
fn ensure_check_home_creates_every_folder_and_runtime_mode() {
    let scratch: tempfile::TempDir = temp_folder("check-home");
    let folder: PathBuf = scratch.path().join("check");
    let folders = ensure_check_home(folder.to_string_lossy().as_ref()).expect("check home");
    assert_eq!(folders.folder, folder.to_string_lossy());
    assert_eq!(folders.home, folder.join("home").to_string_lossy());
    assert_eq!(folders.runtime, folder.join("runtime").to_string_lossy());
    assert_eq!(folders.temporary, folder.join("tmp").to_string_lossy());
    for name in ["home", "runtime", "tmp", "cache", "config", "data", "state"] {
        assert!(folder.join(name).is_dir(), "{name} exists");
    }
    let runtime_mode: u32 = fs::metadata(folder.join("runtime"))
        .expect("runtime metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(runtime_mode, 0o700);
}

#[test]
fn ensure_check_home_reports_a_folder_that_cannot_be_made() {
    let scratch: tempfile::TempDir = temp_folder("check-home-failure");
    let blocker: PathBuf = scratch.path().join("blocker");
    fs::write(blocker.as_path(), "not a directory\n").expect("blocker file is written");
    let blocked: String = blocker.join("check").to_string_lossy().into_owned();
    let error = ensure_check_home(blocked.as_str()).expect_err("blocked folder is refused");
    assert_eq!(error.name(), "Error");
    assert!(
        error.message().to_lowercase().contains("directory"),
        "the refusal names the folder failure: {}",
        error.message()
    );
}

#[test]
fn resolve_guest_home_prefers_check_home_over_home() {
    let scratch: tempfile::TempDir = temp_folder("resolve-home");
    let check: PathBuf = scratch.path().join("check");
    let plain_home: PathBuf = scratch.path().join("home");
    let environment: BTreeMap<String, String> = environment_of(&[
        ("CHECK_HOME", check.to_string_lossy().as_ref()),
        ("HOME", plain_home.to_string_lossy().as_ref()),
    ]);
    assert_eq!(
        resolve_guest_home(&environment).expect("named home"),
        check.join("home").to_string_lossy()
    );
    let plain: BTreeMap<String, String> =
        environment_of(&[("HOME", plain_home.to_string_lossy().as_ref())]);
    assert_eq!(
        resolve_guest_home(&plain).expect("plain home"),
        plain_home.to_string_lossy()
    );
    let empty: BTreeMap<String, String> = environment_of(&[
        ("CHECK_HOME", ""),
        ("HOME", plain_home.to_string_lossy().as_ref()),
    ]);
    assert_eq!(
        resolve_guest_home(&empty).expect("empty check home uses home"),
        plain_home.to_string_lossy()
    );
}

#[test]
fn guest_child_environment_drops_session_places_and_keeps_inherited_variables() {
    let scratch: tempfile::TempDir = temp_folder("child-env");
    let check: PathBuf = scratch.path().join("check");
    let environment: BTreeMap<String, String> = environment_of(&[
        ("CHECK_HOME", check.to_string_lossy().as_ref()),
        ("HOME", "/a/old-home"),
        ("PATH", "/fixed/bin"),
        ("LANG", "C"),
        ("FIXTURE_EXTRA", "kept"),
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
        ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ("XDG_CACHE_HOME", "/a/old-cache"),
        ("XDG_CONFIG_HOME", "/a/old-config"),
        ("XDG_DATA_HOME", "/a/old-data"),
        ("XDG_STATE_HOME", "/a/old-state"),
    ]);
    let given = guest_child_environment(&environment)
        .expect("child environment")
        .expect("named variables");
    let map: BTreeMap<String, String> = given.into_iter().collect();
    let folder_text: String = check.to_string_lossy().into_owned();
    assert_eq!(
        map.get("CHECK_HOME").map(String::as_str),
        Some(folder_text.as_str())
    );
    assert_eq!(
        map.get("HOME").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("home")]).as_str())
    );
    assert_eq!(
        map.get("TMPDIR").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("tmp")]).as_str())
    );
    assert_eq!(
        map.get("TMP").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("tmp")]).as_str())
    );
    assert_eq!(
        map.get("XDG_RUNTIME_DIR").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("runtime")]).as_str())
    );
    assert_eq!(
        map.get("XDG_CACHE_HOME").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("cache")]).as_str())
    );
    assert_eq!(
        map.get("XDG_CONFIG_HOME").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("config")]).as_str())
    );
    assert_eq!(
        map.get("XDG_DATA_HOME").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("data")]).as_str())
    );
    assert_eq!(
        map.get("XDG_STATE_HOME").map(String::as_str),
        Some(join_posix(&[folder_text.clone(), String::from("state")]).as_str())
    );
    assert_eq!(map.get("PATH").map(String::as_str), Some("/fixed/bin"));
    assert_eq!(map.get("LANG").map(String::as_str), Some("C"));
    assert_eq!(map.get("FIXTURE_EXTRA").map(String::as_str), Some("kept"));
    assert!(!map.contains_key("DBUS_SESSION_BUS_ADDRESS"));
}

#[test]
fn guest_child_environment_from_pairs_matches_the_map_rule() {
    let scratch: tempfile::TempDir = temp_folder("child-env-pairs");
    let check: PathBuf = scratch.path().join("check");
    let inherited: Vec<(String, String)> = pairs_of(&[
        ("CHECK_HOME", check.to_string_lossy().as_ref()),
        ("HOME", "/a/old-home"),
        ("PATH", "/fixed/bin"),
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/real/bus"),
        ("XDG_RUNTIME_DIR", "/real/runtime"),
    ]);
    let given = guest_child_environment_from_pairs(inherited.as_slice())
        .expect("child environment")
        .expect("named variables");
    let map: BTreeMap<String, String> = given.into_iter().collect();
    let folder_text: String = check.to_string_lossy().into_owned();
    assert_eq!(
        map.get("CHECK_HOME").map(String::as_str),
        Some(folder_text.as_str())
    );
    assert_eq!(map.get("PATH").map(String::as_str), Some("/fixed/bin"));
    assert!(!map.contains_key("DBUS_SESSION_BUS_ADDRESS"));
    let empty: Vec<(String, String)> = pairs_of(&[("CHECK_HOME", ""), ("HOME", "/a/home")]);
    assert_eq!(
        guest_child_environment_from_pairs(empty.as_slice()).expect("empty is absent"),
        None
    );
}

#[test]
fn guest_child_environment_answers_absence_without_check_home() {
    let environment: BTreeMap<String, String> = environment_of(&[("HOME", "/a/home")]);
    assert_eq!(
        guest_child_environment(&environment).expect("no refusal"),
        None
    );
    let empty: BTreeMap<String, String> =
        environment_of(&[("HOME", "/a/home"), ("CHECK_HOME", "")]);
    assert_eq!(
        guest_child_environment(&empty).expect("empty is absent"),
        None
    );
    let from_pairs: Vec<(String, String)> = pairs_of(&[("HOME", "/a/home")]);
    assert_eq!(
        guest_child_environment_from_pairs(from_pairs.as_slice()).expect("no refusal"),
        None
    );
}

#[test]
fn guest_child_environment_reports_an_unmakeable_check_home() {
    let scratch: tempfile::TempDir = temp_folder("child-env-failure");
    let blocker: PathBuf = scratch.path().join("blocker");
    fs::write(blocker.as_path(), "not a directory\n").expect("blocker file is written");
    let blocked_text: String = blocker.join("check").to_string_lossy().into_owned();
    let environment: BTreeMap<String, String> =
        environment_of(&[("CHECK_HOME", blocked_text.as_str()), ("HOME", "/a/home")]);
    let error = guest_child_environment(&environment).expect_err("blocked check home is refused");
    assert_eq!(error.name(), "Error");
    assert!(
        error.message().to_lowercase().contains("directory"),
        "the refusal names the folder failure: {}",
        error.message()
    );
}

#[test]
fn process_home_matches_node_home_variable_rules() {
    let present: BTreeMap<String, String> = environment_of(&[("HOME", "/a/home")]);
    assert_eq!(
        process_home_directory(&present).expect("present"),
        "/a/home"
    );
    let empty: BTreeMap<String, String> = environment_of(&[("HOME", "")]);
    assert_eq!(process_home_directory(&empty).expect("empty"), "");
    let absent: BTreeMap<String, String> = BTreeMap::new();
    let fallback: String = process_home_directory(&absent).expect("fallback home");
    assert!(!fallback.is_empty());
    assert!(fallback.starts_with('/'));
}

#[test]
fn passwd_text_lookup_handles_matching_and_missing_accounts() {
    let passwd: &str =
        "root:x:0:0:root:/root:/bin/bash\nuser:x:1000:1000:user:/home/user:/bin/bash\n";
    assert_eq!(
        home_from_passwd_text(1000, passwd),
        Some(String::from("/home/user"))
    );
    assert_eq!(home_from_passwd_text(2000, passwd), None);
    assert_eq!(home_from_passwd_text(1000, "short:x:1000\n"), None);
    assert_eq!(
        home_from_passwd_text(1000, "empty:x:1000:1000:e::/bin/bash\n"),
        None
    );
}

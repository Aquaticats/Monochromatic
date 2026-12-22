//! Sidecar tests for the step 22 driver's environment and hostname helpers.

use super::{
    backend_hostname_of,
    check_home_named,
    ensure_check_home,
    guest_child_environment,
    home_from_passwd_text,
    process_home_directory,
    provider_records_directory,
    resolve_guest_home,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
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

#[test]
fn check_home_named_answers_absent_empty_and_named_values() {
    let absent: BTreeMap<String, String> = BTreeMap::new();
    assert_eq!(check_home_named(&absent), None);
    let empty: BTreeMap<String, String> = environment_of(&[("CHECK_HOME", "")]);
    assert_eq!(check_home_named(&empty), None);
    let named: BTreeMap<String, String> = environment_of(&[("CHECK_HOME", "/a/check")]);
    assert_eq!(check_home_named(&named), Some(String::from("/a/check")));
}

#[test]
fn ensure_check_home_creates_every_folder_and_runtime_mode() {
    let scratch: tempfile::TempDir = temp_folder("check-home");
    let folder: PathBuf = scratch.path().join("check");
    let folders = ensure_check_home(folder.to_string_lossy().as_ref()).expect("check home");
    assert_eq!(folders.folder, folder.to_string_lossy());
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
    let plain: BTreeMap<String, String> = environment_of(&[("HOME", plain_home.to_string_lossy().as_ref())]);
    assert_eq!(
        resolve_guest_home(&plain).expect("plain home"),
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
        ("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus"),
        ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ("XDG_CACHE_HOME", "/a/old-cache"),
    ]);
    let given = guest_child_environment(&environment)
        .expect("child environment")
        .expect("named variables");
    let map: BTreeMap<String, String> = given.into_iter().collect();
    assert_eq!(map.get("CHECK_HOME").map(String::as_str), Some(check.to_string_lossy().as_ref()));
    assert_eq!(map.get("HOME").map(String::as_str), Some(check.join("home").to_string_lossy().as_ref()));
    assert_eq!(map.get("TMPDIR").map(String::as_str), Some(check.join("tmp").to_string_lossy().as_ref()));
    assert_eq!(map.get("TMP").map(String::as_str), Some(check.join("tmp").to_string_lossy().as_ref()));
    assert_eq!(map.get("XDG_RUNTIME_DIR").map(String::as_str), Some(check.join("runtime").to_string_lossy().as_ref()));
    assert_eq!(map.get("XDG_CACHE_HOME").map(String::as_str), Some(check.join("cache").to_string_lossy().as_ref()));
    assert_eq!(map.get("XDG_CONFIG_HOME").map(String::as_str), Some(check.join("config").to_string_lossy().as_ref()));
    assert_eq!(map.get("XDG_DATA_HOME").map(String::as_str), Some(check.join("data").to_string_lossy().as_ref()));
    assert_eq!(map.get("XDG_STATE_HOME").map(String::as_str), Some(check.join("state").to_string_lossy().as_ref()));
    assert_eq!(map.get("PATH").map(String::as_str), Some("/fixed/bin"));
    assert_eq!(map.get("LANG").map(String::as_str), Some("C"));
    assert!(!map.contains_key("DBUS_SESSION_BUS_ADDRESS"));
}

#[test]
fn guest_child_environment_answers_absence_without_check_home() {
    let environment: BTreeMap<String, String> = environment_of(&[("HOME", "/a/home")]);
    assert_eq!(guest_child_environment(&environment).expect("no refusal"), None);
}

#[test]
fn process_home_matches_node_home_variable_rules() {
    let present: BTreeMap<String, String> = environment_of(&[("HOME", "/a/home")]);
    assert_eq!(process_home_directory(&present).expect("present"), "/a/home");
    let empty: BTreeMap<String, String> = environment_of(&[("HOME", "")]);
    assert_eq!(process_home_directory(&empty).expect("empty"), "");
    let absent: BTreeMap<String, String> = BTreeMap::new();
    let fallback: String = process_home_directory(&absent).expect("fallback home");
    assert!(!fallback.is_empty());
    assert!(fallback.starts_with('/'));
}

#[test]
fn passwd_text_lookup_handles_matching_and_missing_accounts() {
    let passwd: &str = "root:x:0:0:root:/root:/bin/bash\nuser:x:1000:1000:user:/home/user:/bin/bash\n";
    assert_eq!(home_from_passwd_text(1000, passwd), Some(String::from("/home/user")));
    assert_eq!(home_from_passwd_text(2000, passwd), None);
    assert_eq!(home_from_passwd_text(1000, "short:x:1000\n"), None);
    assert_eq!(home_from_passwd_text(1000, "empty:x:1000:1000:e::/bin/bash\n"), None);
}

#[test]
fn backend_hostname_reads_the_virtual_provider_record() {
    let scratch: tempfile::TempDir = temp_folder("provider");
    let records: PathBuf = scratch.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("records folder");
    fs::write(records.join("libvirt-guest.json"), b"{\"provider\":\"libvirt\"}\n").expect("libvirt record");
    fs::write(records.join("beam-guest.json"), b"{\"provider\":\"beam\"}\n").expect("beam record");
    fs::write(records.join("bad-json.json"), b"not json\n").expect("bad record");
    fs::write(records.join("unknown.json"), b"{\"provider\":\"hetzner\"}\n").expect("unknown record");
    let libvirt = guest_backend_of(GuestBackendKind::Libvirt);
    let ovh = guest_backend_of(GuestBackendKind::Ovh);
    let virtual_backend = guest_backend_of(GuestBackendKind::LocalBeamGcloud);
    assert_eq!(backend_hostname_of(&libvirt, "guest-a", records.as_path()), "guest-a");
    assert_eq!(backend_hostname_of(&ovh, "guest-a", records.as_path()), "mvm-guest-a");
    assert_eq!(
        backend_hostname_of(&virtual_backend, "libvirt-guest", records.as_path()),
        "libvirt-guest"
    );
    assert_eq!(
        backend_hostname_of(&virtual_backend, "beam-guest", records.as_path()),
        "mvm-beam-guest"
    );
    assert_eq!(
        backend_hostname_of(&virtual_backend, "missing-guest", records.as_path()),
        "mvm-missing-guest"
    );
    assert_eq!(
        backend_hostname_of(&virtual_backend, "bad-json", records.as_path()),
        "mvm-bad-json"
    );
    assert_eq!(
        backend_hostname_of(&virtual_backend, "unknown", records.as_path()),
        "mvm-unknown"
    );
}

#[test]
fn provider_records_directory_honors_trimmed_override_or_home() {
    assert_eq!(
        provider_records_directory("/a/home", Some(" /records ")),
        PathBuf::from("/records")
    );
    assert_eq!(
        provider_records_directory("/a/home", Some("   ")),
        PathBuf::from("/a/home/.local/share/mvm/provider-records")
    );
    assert_eq!(
        provider_records_directory("/a/home", None),
        PathBuf::from("/a/home/.local/share/mvm/provider-records")
    );
}

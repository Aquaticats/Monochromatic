//! Sidecar tests for the step 22 driver's provider environment helpers.

use super::{
    backend_hostname_of,
    provider_records_directory,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use std::fs;
use std::path::PathBuf;

fn temp_folder(name: &str) -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _name: &str = name;
    return tempfile::tempdir_in(parent.as_path()).expect("temp folder");
}

#[test]
fn backend_hostname_reads_the_virtual_provider_record() {
    let scratch: tempfile::TempDir = temp_folder("provider");
    let records: PathBuf = scratch.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("records folder");
    fs::write(
        records.join("libvirt-guest.json"),
        b"{\"provider\":\"libvirt\"}\n",
    )
    .expect("libvirt record");
    fs::write(
        records.join("beam-guest.json"),
        b"{\"provider\":\"beam\"}\n",
    )
    .expect("beam record");
    fs::write(records.join("bad-json.json"), b"not json\n").expect("bad record");
    fs::write(
        records.join("unknown.json"),
        b"{\"provider\":\"hetzner\"}\n",
    )
    .expect("unknown record");
    let libvirt = guest_backend_of(GuestBackendKind::Libvirt);
    let ovh = guest_backend_of(GuestBackendKind::Ovh);
    let virtual_backend = guest_backend_of(GuestBackendKind::AsksEachPlaceInTurn);
    assert_eq!(
        backend_hostname_of(&libvirt, "guest-a", records.as_path()),
        "guest-a"
    );
    assert_eq!(
        backend_hostname_of(&ovh, "guest-a", records.as_path()),
        "mvm-guest-a"
    );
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

//! Tests for `config_store.rs`.
//!
//! These deliberately do not write to the real `%ProgramData%\wfwc` — that
//! directory is shared with the service and with any real watches the user has.
//! Only path derivation and the pure logic are covered here;
//! the ACL behaviour
//! is exercised by the integration suite,
//! which needs elevation anyway.

use super::*;

#[test]
fn the_data_directory_lives_under_program_data() {
    // Not %APPDATA%: the service runs as LocalSystem and has no user profile, so
    // a per-user path would be invisible to it.
    let dir = data_dir();
    let text = dir.to_string_lossy().to_lowercase();
    assert!(text.contains("programdata"), "got {}", dir.display());
    assert!(text.ends_with("wfwc"), "got {}", dir.display());
}

#[test]
fn every_stored_file_sits_inside_the_data_directory() {
    let dir = data_dir();
    for p in [config_path(), policy_backup_path(), log_dir()] {
        assert!(
            p.starts_with(&dir),
            "{} escaped {}",
            p.display(),
            dir.display()
        );
    }
}

#[test]
fn the_config_file_is_named_predictably() {
    assert_eq!(
        config_path()
            .file_name()
            .expect("test step succeeds")
            .to_string_lossy(),
        "watches.json"
    );
}

#[test]
fn the_sddl_severs_inheritance_and_keeps_users_read_only() {
    // This string is a security control, so its shape is pinned rather than
    // trusted. `D:P` is the part that matters most: without the P, the entries
    // inherited from %ProgramData% still apply and may grant Users write access,
    // which would let an unprivileged user drive a LocalSystem service into
    // creating arbitrary firewall rules.
    assert!(
        DATA_DIR_SDDL.starts_with("D:P"),
        "inheritance must be blocked"
    );
    assert!(DATA_DIR_SDDL.contains("(A;OICI;FA;;;SY)"), "SYSTEM full");
    assert!(
        DATA_DIR_SDDL.contains("(A;OICI;FA;;;BA)"),
        "Administrators full"
    );
    assert!(
        DATA_DIR_SDDL.contains("(A;OICI;FR;;;BU)"),
        "Users READ only"
    );
    assert!(
        !DATA_DIR_SDDL.contains(";FA;;;BU"),
        "Users must never have full access"
    );
}

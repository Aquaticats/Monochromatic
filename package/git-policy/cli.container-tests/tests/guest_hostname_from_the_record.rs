//! The virtual backend decides where a guest runs only after creation.
//! A command made before that choice must read the record again when it checks a hostname.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    PROVIDER_RECORDS_DIR_ENV,
    guest_backend_of,
};
use std::path::Path;
use std::process::Command;

/// Run the comparison in a child process so its home and override never affect other tests.
#[test]
fn a_virtual_backend_rechecks_the_machine_record() {
    let stage = "RUN_GUEST_HOSTNAME_COMPARISON";
    if let Some(directory) = std::env::var_os(stage) {
        let records = Path::new(&directory);
        assert!(records.starts_with(env!("CARGO_TARGET_TMPDIR")));
        compare_hostnames(records);
        return;
    }
    for use_override in [false, true] {
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("guest workspace");
        let home = directory.path();
        let records = if use_override {
            home.join("chosen")
        } else {
            home.join(".local/share/mvm/provider-records")
        };
        std::fs::create_dir_all(&records).expect("provider record folder");
        let mut child = Command::new(std::env::current_exe().expect("test executable"));
        child
            .args([
                "--exact",
                "a_virtual_backend_rechecks_the_machine_record",
                "--nocapture",
            ])
            .env_clear()
            .env("HOME", home)
            .env(stage, &records);
        // What:
        //  `MONOCHROMATIC_REAL_HOME` tells `monochromatic_empty_home` this child was handed its home on purpose.
        // Why:
        //  the child starts with a cleared environment,
        //  so the harness would otherwise replace its stand-in home with an empty one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // process.env.MONOCHROMATIC_REAL_HOME = home;
        // ```
        child.env("MONOCHROMATIC_REAL_HOME", home);
        if use_override {
            child.env(PROVIDER_RECORDS_DIR_ENV, format!(" {} ", records.display()));
        }
        let output = child.output().expect("isolated hostname check");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{error}");
        assert!(
            error.contains(&format!(
                "the virtual provider record {}",
                records.display()
            )),
            "{error}"
        );
        assert!(
            error.contains("malformed.json could not be read"),
            "{error}"
        );
        assert!(
            error.contains("unreadable.json could not be read"),
            "{error}"
        );
        assert!(!error.contains("missing.json"), "{error}");
        assert!(!error.contains("fixture-private-text"), "{error}");
    }
}

/// Compare both APIs with the hostname choices of mvm-guest-backend.ts on the same records.
fn compare_hostnames(records: &Path) {
    let virtual_backend = guest_backend_of(GuestBackendKind::AsksEachPlaceInTurn);
    let words = execution_backend_words_of(&virtual_backend);
    assert_eq!(virtual_backend.hostname_of("missing"), "mvm-missing");
    assert_eq!(words.hostname_of("machine"), "mvm-machine");
    for (provider, expected) in [
        ("libvirt", "machine"),
        ("beam", "mvm-machine"),
        ("gcloud", "mvm-machine"),
        ("libvirt", "machine"),
    ] {
        let record = std::collections::BTreeMap::from([("provider", provider)]);
        let body = serde_json::to_vec(&record).expect("encode guest provider");
        std::fs::write(records.join("machine.json"), body).expect("guest created");
        assert_eq!(virtual_backend.hostname_of("machine"), expected);
        assert_eq!(words.hostname_of("machine"), expected);
    }
    let explicit = execution_backend_words_with_provider(&virtual_backend, "beam");
    assert_eq!(explicit.hostname_of("machine"), "mvm-machine");
    let cloud = guest_backend_of(GuestBackendKind::Beam);
    assert_eq!(cloud.hostname_of("machine"), "mvm-machine");
    std::fs::write(records.join("malformed.json"), "fixture-private-text")
        .expect("malformed record");
    std::fs::create_dir(records.join("unreadable.json")).expect("directory where a record belongs");
    assert_eq!(virtual_backend.hostname_of("malformed"), "mvm-malformed");
    assert_eq!(words.hostname_of("unreadable"), "mvm-unreadable");
}

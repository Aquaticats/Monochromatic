//! Sidecar tests for the guest shared-folder preparation.

use super::*;

fn libvirt_backend() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: vec![String::from("--backend"), String::from("libvirt")],
        root_words: Vec::new(),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/shared/"),
        makes_the_shared_folder: None,
        hostname_rule:
            git_policy_rented_try::guest_script_backend_words::GuestHostnameRule::TheNameItself,
    };
}

fn ovh_backend() -> GuestScriptBackendWords {
    let command: Vec<String> = [
        "install",
        "--directory",
        "--owner",
        "ubuntu",
        "--group",
        "ubuntu",
        "--mode",
        "0755",
        "/mnt/shared",
    ]
    .iter()
    .map(|word| return String::from(*word))
    .collect();
    return GuestScriptBackendWords {
        mvm_argument_words: vec![String::from("--backend"), String::from("ovh")],
        root_words: vec![
            String::from("sudo"),
            String::from("--non-interactive"),
            String::from("--"),
        ],
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/mnt/shared/"),
        makes_the_shared_folder: Some(command),
        hostname_rule:
            git_policy_rented_try::guest_script_backend_words::GuestHostnameRule::PrefixedWithMvm,
    };
}

/// The virtual provider's words,
/// for a machine it made on one provider.
fn virtual_backend_on(provider: &str) -> GuestScriptBackendWords {
    let mut backend: GuestScriptBackendWords = ovh_backend();
    backend.mvm_argument_words = vec![String::from("--backend"), String::from("auto")];
    backend.hostname_rule =
        git_policy_rented_try::guest_script_backend_words::GuestHostnameRule::FromProvider(
            String::from(provider),
        );
    return backend;
}

/// A local machine's folder is the host's,
/// so its owner is left alone,
/// while a rented machine needs the folder made.
#[test]
fn the_virtual_provider_makes_the_folder_only_on_a_rented_machine() {
    for (provider, expected_calls) in [("libvirt", 0), ("gcloud", 1), ("beam", 1)] {
        let backend: GuestScriptBackendWords = virtual_backend_on(provider);
        let mut prepared: PreparedGuests = PreparedGuests::new();
        let mut calls: usize = 0;
        let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
            &mut prepared,
            &backend,
            "guest-a",
            |_argument_words| {
                calls += 1;
                return 0;
            },
            || return String::new(),
        );
        assert!(checked.is_ok(), "{provider}");
        assert_eq!(calls, expected_calls, "{provider}");
    }
}

#[test]
fn runs_nothing_on_a_backend_that_mounts_the_folder_itself() {
    let backend: GuestScriptBackendWords = libvirt_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut asked: Vec<Vec<String>> = Vec::new();
    let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
        &mut prepared,
        &backend,
        "guest-a",
        |argument_words| {
            asked.push(argument_words.to_vec());
            return 0;
        },
        || return String::new(),
    );
    assert!(checked.is_ok());
    assert!(asked.is_empty());
}

#[test]
fn makes_the_folder_once_on_a_backend_without_a_share_owned_by_the_pushes_account() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut asked: Vec<Vec<String>> = Vec::new();
    let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
        &mut prepared,
        &backend,
        "guest-a",
        |argument_words| {
            asked.push(argument_words.to_vec());
            return 0;
        },
        || return String::new(),
    );
    assert!(checked.is_ok());
    assert_eq!(
        asked,
        vec![vec![
            String::from("install"),
            String::from("--directory"),
            String::from("--owner"),
            String::from("ubuntu"),
            String::from("--group"),
            String::from("ubuntu"),
            String::from("--mode"),
            String::from("0755"),
            String::from("/mnt/shared"),
        ]]
    );
}

#[test]
fn asks_once_for_a_guest_however_many_pushes_a_run_makes() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut asked: Vec<Vec<String>> = Vec::new();
    for _push in 0..3 {
        let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
            &mut prepared,
            &backend,
            "guest-a",
            |argument_words| {
                asked.push(argument_words.to_vec());
                return 0;
            },
            || return String::new(),
        );
        assert!(checked.is_ok());
    }
    assert_eq!(asked.len(), 1);
}

#[test]
fn asks_again_for_another_guest() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut asked: Vec<Vec<String>> = Vec::new();
    for name in ["guest-b", "guest-c"] {
        let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
            &mut prepared,
            &backend,
            name,
            |argument_words| {
                asked.push(argument_words.to_vec());
                return 0;
            },
            || return String::new(),
        );
        assert!(checked.is_ok());
    }
    assert_eq!(asked.len(), 2);
}

#[test]
fn refuses_in_words_naming_the_command_and_its_status_when_the_folder_could_not_be_made() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let refused: GuestScriptRefusal = ensure_the_guest_shared_folder(
        &mut prepared,
        &backend,
        "guest-a",
        |_| return 2,
        || {
            return String::new();
        },
    )
    .expect_err("status 2 refuses");
    let said: String = refused.to_string();
    assert!(said.contains("exited 2"), "{said}");
    assert!(said.contains("/mnt/shared"), "{said}");
    assert!(said.contains("no pushed file could reach it"), "{said}");
    assert_eq!(refused.name(), "Error");
}

#[test]
fn carries_what_mvm_answered_so_a_provider_read_failure_is_told_apart() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let refused: GuestScriptRefusal = ensure_the_guest_shared_folder(
        &mut prepared,
        &backend,
        "guest-a",
        |_| return 1,
        || {
            return String::from(
                "mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n",
            );
        },
    )
    .expect_err("status 1 refuses");
    let said: String = refused.to_string();
    assert!(said.contains("mvm said: mvm: OVHcloud GET"), "{said}");
    assert!(said.contains("'guest-a' stands"), "{said}");
}

#[test]
fn forget_prepared_guests_runs_the_folder_command_again() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut asked: usize = 0;
    for _ in 0..2 {
        prepared.forget_prepared_guests();
        let checked: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
            &mut prepared,
            &backend,
            "guest-a",
            |_| {
                asked += 1;
                return 0;
            },
            || return String::new(),
        );
        assert!(checked.is_ok());
    }
    assert_eq!(asked, 2);
}

#[test]
fn shared_folder_command_argument_words_preserve_backend_and_root_order() {
    let backend: GuestScriptBackendWords = ovh_backend();
    let command: Vec<String> = backend
        .makes_the_shared_folder
        .clone()
        .expect("ovh makes the folder");
    assert_eq!(
        shared_folder_command_argument_words(&backend, "guest-a", &command),
        vec![
            String::from("--backend"),
            String::from("ovh"),
            String::from("exec"),
            String::from("guest-a"),
            String::from("--"),
            String::from("sudo"),
            String::from("--non-interactive"),
            String::from("--"),
            String::from("install"),
            String::from("--directory"),
            String::from("--owner"),
            String::from("ubuntu"),
            String::from("--group"),
            String::from("ubuntu"),
            String::from("--mode"),
            String::from("0755"),
            String::from("/mnt/shared"),
        ]
    );
}

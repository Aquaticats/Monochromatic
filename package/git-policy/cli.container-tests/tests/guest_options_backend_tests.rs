//! Compare the ported guest backend records,
//! resolution and provider records with the captured fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mvm-guest backend fixtures', () => { ... });
//! ```

use monochromatic_empty_home as _;

// Share fixture loading and JSON summary helpers.
pub mod guest_options_support;

// Import backend functions and types under test.
use git_policy_cli_container_tests::guest_options_backend::{
    ALL_GUEST_BACKEND_KINDS,
    GUEST_BACKEND_ENV_VAR,
    GuestBackend,
    GuestBackendKind,
    all_guest_backends,
    guest_backend_of,
    is_guest_backend_kind,
    kind_of,
    kind_word,
    machine_provider_name_of,
    provider_records_folder,
    recorded_provider_of,
    virtual_guest_hostname_of,
};
// Import backend resolution and the backend word helper under test.
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
// Import the shared test helpers.
use guest_options_support::{
    backend_of_word,
    disposable_folder,
    fixture,
    object_of,
    option_bool,
    option_words,
    string_array,
    string_list,
};
// Import Path for the provider folder branch test.
use std::path::Path;
// Import Value for semantic JSON comparisons against fixtures.
use serde_json::Value;

/// Build the JSON summary of one backend's captured facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendFactsValue(backend): unknown { ... }
/// ```
fn backend_facts_value(backend: &GuestBackend) -> Value {
    // Compare every fact the TypeScript table holds under its field name.
    return object_of(vec![
        ("kind", Value::from(kind_word(backend.kind))),
        ("mvmArgumentWords", string_list(&backend.mvm_argument_words)),
        (
            "createMachineKindWords",
            string_list(&backend.create_machine_kind_words),
        ),
        ("rootWords", string_list(&backend.root_words)),
        (
            "guestSharedFolder",
            Value::from(backend.guest_shared_folder.as_str()),
        ),
        (
            "pushDestinationOfATarGz",
            Value::from(backend.push_destination_of("a.tar.gz").as_str()),
        ),
        (
            "hostnameOfGuestA",
            Value::from(backend.hostname_of("guest-a").as_str()),
        ),
        (
            "makesTheSharedFolder",
            option_words(&backend.makes_the_shared_folder),
        ),
        (
            "commandsRunAsRoot",
            option_bool(backend.commands_run_as_root),
        ),
        ("actionWords", option_words(&backend.action_words)),
    ]);
}

/// Every backend kind's facts,
/// membership checks and resolution outcomes match the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [kind, expected] of Object.entries(backendTable)) assertEquals(backendFacts(kind), expected);
/// ```
#[test]
fn backend_table_and_resolution_match_captured_cases() {
    // Load the backend fixture and compare each kind's facts.
    let document: Value = fixture("backend.json");
    let table: &serde_json::Map<String, Value> =
        document["backendTable"].as_object().expect("backend table");
    assert_eq!(
        table.len(),
        ALL_GUEST_BACKEND_KINDS.len(),
        "backend table size"
    );
    for kind in ALL_GUEST_BACKEND_KINDS {
        let word: &str = kind_word(kind);
        let backend = guest_backend_of(kind);
        assert_eq!(
            backend_facts_value(&backend),
            table[word],
            "backend facts {word}"
        );
    }
    // Check membership and parsing for each kind word candidate.
    let kind_cases: &Vec<Value> = document["isGuestBackendKindCases"]
        .as_array()
        .expect("kind cases");
    assert!(!kind_cases.is_empty(), "kind fixture has cases");
    for case in kind_cases {
        let word: &str = case["input"].as_str().expect("kind word");
        let expected: bool = case["expected"].as_bool().expect("kind bool");
        assert_eq!(
            Value::Bool(is_guest_backend_kind(word)),
            case["expected"],
            "kind case {}",
            case["name"]
        );
        assert_eq!(
            kind_of(word).is_some(),
            expected,
            "kind_of case {}",
            case["name"]
        );
    }
    // Check each accepted and refused backend resolution.
    let resolve_cases: &Vec<Value> = document["resolveCases"].as_array().expect("resolve cases");
    assert!(!resolve_cases.is_empty(), "resolve fixture has cases");
    for case in resolve_cases {
        // Borrow nullable raw word and optional environment word.
        let raw: Option<&str> = case["input"]["raw"].as_str();
        let env_word: Option<&str> = case["input"]["env"]
            .as_object()
            .expect("env object")
            .get(GUEST_BACKEND_ENV_VAR)
            .and_then(|value| return value.as_str());
        // Compare the resolved backend or typed refusal.
        let actual: Value = match resolve_guest_backend(raw, env_word) {
            Ok(backend) => object_of(vec![
                ("ok", Value::Bool(true)),
                (
                    "value",
                    object_of(vec![
                        ("kind", Value::from(kind_word(backend.kind))),
                        ("mvmArgumentWords", string_list(&backend.mvm_argument_words)),
                    ]),
                ),
            ]),
            Err(error) => object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_of(vec![
                        ("name", Value::from(error.name())),
                        ("message", Value::from(error.message())),
                    ]),
                ),
            ]),
        };
        assert_eq!(actual, case["expected"], "resolve case {}", case["name"]);
    }
}

/// Captured backend words,
/// virtual hostnames and provider record reads match the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertEquals(guestBackendWordOf({ argv }), c.expected);
/// ```
#[test]
fn backend_word_hostname_and_provider_records_match_captured_cases() {
    // Load the backend fixture and check each backend word lookup.
    let document: Value = fixture("backend.json");
    let word_cases: &Vec<Value> = document["guestBackendWordCases"]
        .as_array()
        .expect("backend word cases");
    assert!(!word_cases.is_empty(), "backend word fixture has cases");
    for case in word_cases {
        let argv: Vec<String> = string_array(&case["input"]["argv"]);
        let actual: String = guest_backend_word_of(&argv);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "backend word case {}",
            case["name"]
        );
    }
    // Check each virtual provider hostname.
    let hostname_cases: &Vec<Value> = document["virtualGuestHostnameCases"]
        .as_array()
        .expect("virtual hostname cases");
    assert!(!hostname_cases.is_empty(), "hostname fixture has cases");
    for case in hostname_cases {
        let name: &str = case["input"]["name"].as_str().expect("guest name");
        let provider: &str = case["input"]["provider"].as_str().expect("provider word");
        let actual: String = virtual_guest_hostname_of(name, provider);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "virtual hostname {}",
            case["expected"]
        );
    }
    // Write each provider record fixture into its own disposable folder.
    let record_cases: &Vec<Value> = document["recordedProviderCases"]
        .as_array()
        .expect("recorded provider cases");
    assert!(
        !record_cases.is_empty(),
        "provider record fixture has cases"
    );
    for case in record_cases {
        let directory = disposable_folder();
        let files: &Vec<Value> = case["input"]["files"].as_array().expect("record files");
        for file in files {
            let file_name: &str = file["name"].as_str().expect("record file name");
            let content: &str = file["content"].as_str().expect("record file content");
            std::fs::write(directory.path().join(file_name), content)
                .expect("write provider record");
        }
        let name: &str = case["input"]["name"].as_str().expect("record machine name");
        let actual: String = recorded_provider_of(name, directory.path());
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "provider record case {}",
            case["name"]
        );
    }
    // Check concrete and virtual provider names.
    let provider_name_cases: &Vec<Value> = document["machineProviderCases"]
        .as_array()
        .expect("machine provider cases");
    assert!(
        !provider_name_cases.is_empty(),
        "machine provider fixture has cases"
    );
    for case in provider_name_cases {
        let directory = disposable_folder();
        let files: &Vec<Value> = case["input"]["files"].as_array().expect("provider files");
        for file in files {
            let file_name: &str = file["name"].as_str().expect("provider file name");
            let content: &str = file["content"].as_str().expect("provider content");
            std::fs::write(directory.path().join(file_name), content).expect("write provider file");
        }
        let kind: &str = case["input"]["kind"].as_str().expect("backend kind");
        let parsed_kind: GuestBackendKind = kind_of(kind).expect("known backend kind");
        let backend = guest_backend_of(parsed_kind);
        let name: &str = case["input"]["name"].as_str().expect("machine name");
        let actual: String = machine_provider_name_of(&backend, name, directory.path());
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "machine provider case {}",
            case["name"]
        );
    }
    // Keep the shared backend builder helper exercised.
    assert_eq!(backend_of_word("ovh").kind, GuestBackendKind::Ovh);
}

/// The default provider folder follows override or home,
/// and all backends stay in kind order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(providerRecordsFolder()).toBe(join(home, '.local/share/mvm/provider-records'));
/// ```
#[test]
fn provider_folder_and_backend_list_cover_their_branches() {
    // Synthetic home and override path exercise both folder branches.
    let home: &Path = Path::new("/home/person");
    let overridden = provider_records_folder(home, Some(" /moved/records "));
    assert_eq!(overridden, Path::new("/moved/records"), "override folder");
    let defaulted = provider_records_folder(home, Some("   "));
    assert_eq!(
        defaulted,
        Path::new("/home/person/.local/share/mvm/provider-records"),
        "default folder"
    );
    // The ordered backend list keeps every kind in table order.
    let list = all_guest_backends();
    assert_eq!(
        list.len(),
        ALL_GUEST_BACKEND_KINDS.len(),
        "backend list size"
    );
    let words: Vec<&str> = list
        .iter()
        .map(|backend| return kind_word(backend.kind))
        .collect();
    assert_eq!(
        words,
        vec!["libvirt", "beam", "ovh", "gcloud", "auto"],
        "backend order"
    );
}

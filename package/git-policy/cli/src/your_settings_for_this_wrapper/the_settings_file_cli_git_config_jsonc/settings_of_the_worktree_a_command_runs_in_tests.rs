//! What:
//!  Disposable-repository controls for per-invocation configuration loading.
//! Why:
//!  The worktree Git reports decides which file is read,
//!  and a rejected file must reach the caller as an error and an event naming it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect((await loadIdentityConfig(identityOf(['-C', nested]))).source).toBe(join(repo, 'monochromatic-git-policy-cli.config.jsonc'));
//! ```
#![cfg(unix)]

/// Import the lookup under test and shared fixtures.
use super::{
    config_invalid_event,
    legacy_warning_events,
    load_identity_config,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::rejected_settings::ConfigError;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::{
    CONFIG_FILE_NAME,
    LoadedConfig,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::CliGitConfig;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::git_facts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Load configuration for the location real Git reports after `-C <directory>`.
fn load(directory: &Path) -> Result<LoadedConfig, ConfigError> {
    let prefix: Vec<OsString> = vec![OsString::from("-C"), directory.as_os_str().to_os_string()];
    let location: RepositoryLocation = git_facts(Path::new(REAL_GIT), prefix.as_slice(), &[])
        .location()
        .expect("location query");
    return load_identity_config(&location.identity);
}

/// The selected worktree's own top-level file is read,
///  from any directory inside it.
#[test]
fn configuration_follows_global_repository_selection() {
    let root: PathBuf = fixture("invocation-selection");
    let first: PathBuf = repository(root.as_path(), "first");
    let second: PathBuf = repository(root.as_path(), "second");
    std::fs::create_dir(first.join("nested")).expect("nested directory");
    std::fs::write(
        first.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "add-explicit": "warn" } }"#,
    )
    .expect("first config");
    std::fs::write(
        second.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "add-explicit": "off" } }"#,
    )
    .expect("second config");
    // A file in a subdirectory is not configuration.
    std::fs::write(first.join("nested").join(CONFIG_FILE_NAME), "invalid").expect("stray file");
    for (directory, source, expected) in [
        (
            first.join("nested"),
            first.join(CONFIG_FILE_NAME),
            Severity::Warn,
        ),
        (second.clone(), second.join(CONFIG_FILE_NAME), Severity::Off),
    ] {
        let loaded: LoadedConfig = load(directory.as_path()).expect("selected configuration");
        assert_eq!(loaded.source, Some(source));
        assert_eq!(
            loaded
                .config
                .policies
                .setting(PolicyId::AddExplicit)
                .severity,
            expected
        );
    }
    remove(root.as_path());
}

/// A linked worktree reads the file at its own top level,
///  not the main worktree's.
#[test]
fn linked_worktree_uses_its_own_top_level() {
    let root: PathBuf = fixture("invocation-linked");
    let main: PathBuf = repository(root.as_path(), "main");
    let linked: PathBuf = root.join("linked");
    git(
        main.as_path(),
        &[
            OsString::from("worktree"),
            OsString::from("add"),
            OsString::from("--quiet"),
            OsString::from("-b"),
            OsString::from("topic"),
            linked.clone().into_os_string(),
        ],
    );
    std::fs::write(
        main.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "final-newline": "off" } }"#,
    )
    .expect("main config");
    std::fs::write(
        linked.join(CONFIG_FILE_NAME),
        r#"{ "policies": { "final-newline": "error" } }"#,
    )
    .expect("linked config");
    let loaded: LoadedConfig = load(linked.as_path()).expect("linked configuration");
    assert_eq!(loaded.source, Some(linked.join(CONFIG_FILE_NAME)));
    assert_eq!(
        loaded
            .config
            .policies
            .setting(PolicyId::FinalNewline)
            .severity,
        Severity::Error
    );
    remove(root.as_path());
}

/// No repository,
///  a bare repository and the inside of `.git` read no file and use the defaults.
#[test]
fn locations_without_a_worktree_use_the_defaults() {
    let root: PathBuf = fixture("invocation-none");
    let main: PathBuf = repository(root.as_path(), "main");
    let bare: PathBuf = root.join("bare.git");
    git(
        root.as_path(),
        &[
            OsString::from("init"),
            OsString::from("--quiet"),
            OsString::from("--bare"),
            bare.clone().into_os_string(),
        ],
    );
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(&plain).expect("plain directory");
    for directory in [plain.clone(), bare.clone(), main.join(".git")] {
        // An invalid file at such a location is never read.
        std::fs::write(directory.join(CONFIG_FILE_NAME), "invalid").expect("stray file");
        assert_eq!(
            load(directory.as_path()),
            Ok(LoadedConfig {
                config: CliGitConfig::defaults(),
                source: None,
                ignored_legacy: Vec::<PathBuf>::new(),
                earlier_name_notice: None,
            }),
            "{directory:?}"
        );
    }
    remove(root.as_path());
}

/// A rejected file is reported with its path and the rejected key.
#[test]
fn a_rejected_file_is_a_configuration_error() {
    let root: PathBuf = fixture("invocation-failures");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let source: PathBuf = repo.join(CONFIG_FILE_NAME);
    std::fs::write(&source, r#"{ "unknown": 1 }"#).expect("invalid config");
    assert_eq!(
        load(repo.as_path()),
        Err(ConfigError::new(
            format!(
                "{}: Unknown configuration key: unknown. Accepted keys: policies, hooks, indexLock, landing, discardedCopies, keepOrphanedOwedIndexRecords, builtFiles.",
                source.display()
            )
            .as_str()
        ))
    );
    remove(root.as_path());
}

/// Events:
///  one `config-invalid` line per rejection;
///  one numbered warning per legacy file,
///  none without a source.
#[test]
fn events_render_configuration_failures_and_legacy_warnings() {
    assert_eq!(
        config_invalid_event(&ConfigError::new(
            "/r/monochromatic-git-policy-cli.config.jsonc: bad \"key\""
        )),
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"/r/monochromatic-git-policy-cli.config.jsonc: bad \\\"key\\\"\",\"hint\":\"Hint: if you just edited monochromatic-git-policy-cli.config.jsonc, fix the key the message names or revert the edit; an unknown key, a wrong type or an unknown policy id fails before any policy runs.\"}\n"
    );
    let loaded: LoadedConfig = LoadedConfig {
        config: CliGitConfig::defaults(),
        source: Some(PathBuf::from(
            "/r/monochromatic-git-policy-cli.config.jsonc",
        )),
        ignored_legacy: vec![
            PathBuf::from("/r/cli-git.config.mjs"),
            PathBuf::from("/r/cli-git.config.ts"),
        ],
        earlier_name_notice: None,
    };
    assert_eq!(
        legacy_warning_events(&loaded),
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"legacy-config-ignored\",\"message\":\"Legacy configuration /r/cli-git.config.mjs is ignored: /r/monochromatic-git-policy-cli.config.jsonc is authoritative for the native monochromatic-git-policy-cli. Remove the legacy file once no TypeScript monochromatic-git-policy-cli reads it.\",\"path\":\"/r/cli-git.config.mjs\",\"hint\":\"Hint: if you are still keeping the old configuration files, delete them once monochromatic-git-policy-cli.config.jsonc holds the settings; they are no longer read.\"}\n\
         {\"schemaVersion\":1,\"sequence\":1,\"type\":\"configuration-warning\",\"code\":\"legacy-config-ignored\",\"message\":\"Legacy configuration /r/cli-git.config.ts is ignored: /r/monochromatic-git-policy-cli.config.jsonc is authoritative for the native monochromatic-git-policy-cli. Remove the legacy file once no TypeScript monochromatic-git-policy-cli reads it.\",\"path\":\"/r/cli-git.config.ts\",\"hint\":\"Hint: if you are still keeping the old configuration files, delete them once monochromatic-git-policy-cli.config.jsonc holds the settings; they are no longer read.\"}\n"
    );
    let without_legacy: LoadedConfig = LoadedConfig {
        config: CliGitConfig::defaults(),
        source: Some(PathBuf::from(
            "/r/monochromatic-git-policy-cli.config.jsonc",
        )),
        ignored_legacy: Vec::<PathBuf>::new(),
        earlier_name_notice: None,
    };
    assert_eq!(legacy_warning_events(&without_legacy), "");
    // Without a JSONC source there is nothing authoritative to compare a legacy file with.
    let without_source: LoadedConfig = LoadedConfig {
        config: CliGitConfig::defaults(),
        source: None,
        ignored_legacy: vec![PathBuf::from("/r/cli-git.config.ts")],
        earlier_name_notice: None,
    };
    assert_eq!(legacy_warning_events(&without_source), "");
}

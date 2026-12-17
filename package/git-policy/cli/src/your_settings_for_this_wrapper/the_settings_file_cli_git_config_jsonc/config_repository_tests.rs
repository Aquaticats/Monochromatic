//! What:
//!  Controls on this repository's own settings file (found by the loader's lookup,
//! so the file's name is free to change),
//! read through the real loader.
//! Why:
//!  The native wrapper runs the four optional policies only when the file lists them,
//! and reads the private rules file only when `rulesFile` names it.
//!  A line dropped from the file would silently stop a policy the incumbent enforced,
//!  so the file the repository ships is checked here instead of an inline copy of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { config } = await loadRepositoryConfig(repositoryRoot);
//! // expect(config.policies['mono/dependent-version-bump'].explicit).toBe(true);
//! ```

/// Import the loader and the settings it produces.
use super::{
    CONFIG_FILE_NAME,
    LoadedConfig,
    load_repository_config,
    settings_file_of,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    ForbiddenStringsOptions,
    MarkdownAutofixOptions,
    MarkdownRule,
    PolicySetting,
    RulesFileEntry,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    Severity,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  The repository top level:
///  this crate sits at `package/git-policy/cli`,
///  three directories below it.
///       `env!` reads a Cargo-provided variable at build time.
/// Why:
///   The gate image copies the file to the same relative place,
///  so one expression serves the host and the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryRoot = resolve(packageDirectory, '../../..');
/// ```
fn repository_root() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
}

/// Load the shipped file;
///  a missing or invalid file fails the test with the path and the loader's words.
fn load_shipped() -> LoadedConfig {
    let root: PathBuf = repository_root();
    return load_repository_config(root.as_path()).unwrap_or_else(|error| {
        panic!(
            "the repository's {CONFIG_FILE_NAME} under {} must load: {}",
            root.display(),
            error.message
        )
    });
}

/// The file the loader read is the repository's JSONC file,
///  not a default.
#[test]
fn the_repository_ships_a_configuration_file() {
    let loaded: LoadedConfig = load_shipped();
    assert_eq!(
        loaded.source,
        Some(settings_file_of(repository_root().as_path()))
    );
}

/// Every optional policy is listed,
///  at the severities the repository chose.
///  An unlisted optional policy is off,
///  so an unlisted one fails this test.
#[test]
fn the_repository_configuration_lists_the_optional_policies() {
    let loaded: LoadedConfig = load_shipped();
    for (id, severity) in [
        (PolicyId::MarkdownAutofix, Severity::Warn),
        (PolicyId::WorktreePlace, Severity::Error),
        (PolicyId::ForbiddenRootContext, Severity::Error),
        (PolicyId::DependentVersionBump, Severity::Error),
        (PolicyId::ForbiddenStrings, Severity::Error),
    ] {
        assert_eq!(
            loaded.config.policies.setting(id),
            PolicySetting {
                id,
                severity,
                explicit: true
            },
            "{id:?} must be listed in the repository configuration at the incumbent's severity"
        );
    }
    assert_eq!(
        loaded
            .config
            .policies
            .setting(PolicyId::ChangedPackageVersionBump),
        PolicySetting {
            id: PolicyId::ChangedPackageVersionBump,
            severity: Severity::Off,
            explicit: false
        },
        "the changed-package version policy stays off until the coordinating session enables it after a wrapper release"
    );
}

/// The scanner reads the two repository appendixes directly,
///  the gitignored sensitive one optional,
///  without depending on an environment variable,
///  and loads the embedded baseline.
#[test]
fn the_repository_configuration_sets_rules_file() {
    let loaded: LoadedConfig = load_shipped();
    assert_eq!(
        loaded.config.policies.forbidden_strings,
        ForbiddenStringsOptions {
            builtin_rules: true,
            rules_files: Some(vec![
                RulesFileEntry {
                    path: String::from("forbidden-strings.append.txt"),
                    optional: false,
                },
                RulesFileEntry {
                    path: String::from("forbidden-strings.append.local.txt"),
                    optional: true,
                },
            ]),
        }
    );
}

/// The Markdown policy keeps the rule and the exclusion the incumbent configuration states.
#[test]
fn the_repository_configuration_keeps_the_markdown_options() {
    let loaded: LoadedConfig = load_shipped();
    assert_eq!(
        loaded.config.policies.markdown_autofix,
        MarkdownAutofixOptions {
            rules: vec![MarkdownRule::LfsImageUrl],
            exclude: vec![String::from("package/ssg/")],
        }
    );
}

/// The repository activates `mono/catalog-specifiers` at `error`,
/// listed explicitly
///  (activated deliberately in d0d1a8bc35 together with the always-run workflow).
///  Changing that is its own change,
/// and the change that makes it flips this control.
#[test]
fn the_repository_configuration_activates_the_catalog_policy_at_error() {
    let loaded: LoadedConfig = load_shipped();
    assert_eq!(
        loaded.config.policies.setting(PolicyId::CatalogSpecifiers),
        PolicySetting {
            id: PolicyId::CatalogSpecifiers,
            severity: Severity::Error,
            explicit: true
        },
        "the catalog policy is listed at error; change it deliberately and update this control"
    );
}

/// A configuration written before the catalog policy shipped still loads,
/// behaves as it did,
/// and leaves the new policy off:
///  the four listed policies keep their severities,
/// and so do an empty file and no file.
#[test]
fn a_configuration_that_does_not_name_the_catalog_policy_behaves_as_before() {
    let root: PathBuf = fixture("config-before-catalog");
    std::fs::write(
        root.join(CONFIG_FILE_NAME),
        concat!(
            "{ \"policies\": { \"markdown/autofix\": [\"warn\", { \"rules\": [\"lfs-image-url\"], \"exclude\": [\"package/ssg/\"] }],\n",
            "  \"mono/dependent-version-bump\": \"error\", \"mono/forbidden-root-context\": \"error\",\n",
            "  \"security/forbidden-strings\": [\"error\", { \"builtinRules\": true }] } }\n"
        ),
    )
    .expect("older configuration");
    let older: LoadedConfig = load_repository_config(root.as_path()).expect("the older file loads");
    for (id, severity, explicit) in [
        (PolicyId::MarkdownAutofix, Severity::Warn, true),
        (PolicyId::ForbiddenRootContext, Severity::Error, true),
        (PolicyId::DependentVersionBump, Severity::Error, true),
        (PolicyId::ForbiddenStrings, Severity::Error, true),
        (PolicyId::ChangedPackageVersionBump, Severity::Off, false),
        (PolicyId::CatalogSpecifiers, Severity::Off, false),
        (PolicyId::WorktreePlace, Severity::Off, false),
    ] {
        assert_eq!(
            older.config.policies.setting(id),
            PolicySetting {
                id,
                severity,
                explicit
            },
            "{id:?}"
        );
    }
    std::fs::write(root.join(CONFIG_FILE_NAME), "{}\n").expect("empty configuration");
    let empty: LoadedConfig = load_repository_config(root.as_path()).expect("the empty file loads");
    assert_eq!(
        empty
            .config
            .policies
            .setting(PolicyId::CatalogSpecifiers)
            .severity,
        Severity::Off
    );
    std::fs::remove_file(root.join(CONFIG_FILE_NAME)).expect("remove");
    let absent: LoadedConfig = load_repository_config(root.as_path()).expect("no file loads");
    assert_eq!(
        absent
            .config
            .policies
            .setting(PolicyId::CatalogSpecifiers)
            .severity,
        Severity::Off
    );
    remove(root.as_path());
}

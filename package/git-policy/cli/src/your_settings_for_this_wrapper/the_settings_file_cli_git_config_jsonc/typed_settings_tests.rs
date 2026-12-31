//! What:
//!  Controls for the typed configuration values themselves.
//! Why:
//!  Rule names are printed in diagnostics and passed to the linter,
//!  and the setting lookup is what every policy asks,
//!  so both are pinned apart from the parser.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(markdownRuleName(markdownRuleFromName('lfs-image-url'))).toBe('lfs-image-url');
//! ```

/// Import the values under test and the registry they are derived from.
use super::{
    CliGitConfig,
    ConcurrencyConfig,
    DEFAULT_RESERVE_AFTER_LOST_RACES,
    DEFAULT_UNPROVEN_OWNER_TIMEOUT_MS,
    MarkdownRule,
    PolicyConfig,
    PolicySetting,
    markdown_rule_from_name,
    markdown_rule_name,
    unlisted_severity,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    POLICY_REGISTRY,
    PolicyId,
    Severity,
};

/// The shipped rules have one exact spelling in both directions;
///  near misses are not rules.
#[test]
fn markdown_rule_names_are_exact_in_both_directions() {
    for (rule, expected) in [
        (MarkdownRule::LfsImageUrl, "lfs-image-url"),
        (MarkdownRule::SemanticLineBreaks, "semantic-line-breaks"),
    ] {
        assert_eq!(markdown_rule_name(rule), expected);
        assert_eq!(markdown_rule_from_name(expected), Some(rule));
        assert_eq!(
            markdown_rule_from_name(markdown_rule_name(rule)),
            Some(rule)
        );
    }
    for name in [
        "",
        "LFS-IMAGE-URL",
        "lfs-image-url ",
        " lfs-image-url",
        "lfs-image-urls",
        "lfs-image",
        "markdown/lfs-image-url",
        "lfs_image_url",
        "SEMANTIC-LINE-BREAKS",
        "semantic-line-breaks ",
        " semantic-line-breaks",
        "markdown/semantic-line-breaks",
        "semantic_line_breaks",
    ] {
        assert_eq!(markdown_rule_from_name(name), None, "{name:?}");
    }
}

/// The severity of a policy the configuration does not name:
///  built-ins at their default,
///  the four optional policies off.
#[test]
fn unlisted_policies_run_only_when_built_in() {
    let mut off: Vec<PolicyId> = Vec::<PolicyId>::new();
    for descriptor in POLICY_REGISTRY {
        if descriptor.off_unless_listed {
            assert_eq!(
                unlisted_severity(descriptor),
                Severity::Off,
                "{}",
                descriptor.name
            );
            off.push(descriptor.id);
        } else {
            assert_eq!(
                unlisted_severity(descriptor),
                descriptor.default_severity,
                "{}",
                descriptor.name
            );
            assert_ne!(
                unlisted_severity(descriptor),
                Severity::Off,
                "{}",
                descriptor.name
            );
        }
    }
    assert_eq!(
        off,
        [
            // Registry order, which is the order the pass runs them in.
            PolicyId::NameDescription,
            PolicyId::WorktreePlace,
            PolicyId::MarkdownAutofix,
            PolicyId::ForbiddenRootContext,
            PolicyId::DependentVersionBump,
            PolicyId::ChangedPackageVersionBump,
            PolicyId::CatalogSpecifiers,
            PolicyId::ForbiddenStrings,
            PolicyId::ForcedPush,
        ]
    );
}

/// The lookup returns each policy's own row,
///  in the defaults and after a change.
#[test]
fn setting_lookup_returns_each_policy_row() {
    let mut config: PolicyConfig = PolicyConfig::defaults();
    assert_eq!(config.settings.len(), POLICY_REGISTRY.len());
    for (index, descriptor) in POLICY_REGISTRY.iter().enumerate() {
        assert_eq!(config.settings[index].id, descriptor.id);
        assert_eq!(
            config.setting(descriptor.id),
            PolicySetting {
                id: descriptor.id,
                severity: unlisted_severity(descriptor),
                explicit: false,
            },
            "{}",
            descriptor.name
        );
    }
    // Changing the last row changes only that policy's answer.
    let last: usize = config.settings.len() - 1;
    let last_id: PolicyId = config.settings[last].id;
    config.settings[last].severity = Severity::Warn;
    config.settings[last].explicit = true;
    assert_eq!(
        config.setting(last_id),
        PolicySetting {
            id: last_id,
            severity: Severity::Warn,
            explicit: true,
        }
    );
    assert_eq!(
        config.setting(PolicyId::RequireRoot).severity,
        Severity::Error
    );
    assert_eq!(
        config.setting(PolicyId::MarkdownAutofix).severity,
        Severity::Off
    );
}

/// A settings list missing a row answers with the unlisted severity instead of stopping Git.
#[test]
fn setting_lookup_falls_back_to_the_unlisted_severity() {
    let mut config: PolicyConfig = PolicyConfig::defaults();
    config.settings.clear();
    for descriptor in POLICY_REGISTRY {
        assert_eq!(
            config.setting(descriptor.id),
            PolicySetting {
                id: descriptor.id,
                severity: unlisted_severity(descriptor),
                explicit: false,
            },
            "{}",
            descriptor.name
        );
    }
}

/// The defaults run the built-ins and `shallow-fetch`,
///  leave the optional policies off,
///  and carry the incumbent tuning and options.
#[test]
fn defaults_run_built_ins_only_with_incumbent_tuning() {
    let defaults: CliGitConfig = CliGitConfig::defaults();
    let mut running: Vec<PolicyId> = Vec::<PolicyId>::new();
    for descriptor in POLICY_REGISTRY {
        let setting: PolicySetting = defaults.policies.setting(descriptor.id);
        assert!(!setting.explicit, "{}", descriptor.name);
        if setting.severity != Severity::Off {
            assert_eq!(
                setting.severity, descriptor.default_severity,
                "{}",
                descriptor.name
            );
            running.push(descriptor.id);
        }
    }
    assert_eq!(
        running,
        [
            PolicyId::RequireRoot,
            PolicyId::LinkedWorktreeOnly,
            PolicyId::BranchWorktreeOnly,
            PolicyId::AddExplicit,
            PolicyId::FinalNewline,
            PolicyId::ShallowFetch,
            PolicyId::RealHome,
        ]
    );
    assert_eq!(defaults.policies, PolicyConfig::defaults());
    assert_eq!(defaults.concurrency, ConcurrencyConfig::defaults());
    assert!(!defaults.concurrency.hooks.concurrent_commits);
    assert_eq!(
        defaults.concurrency.index_lock.unproven_owner_timeout_ms,
        DEFAULT_UNPROVEN_OWNER_TIMEOUT_MS
    );
    // A zero timeout would give up on an unproven owner at once.
    const { assert!(DEFAULT_UNPROVEN_OWNER_TIMEOUT_MS > 0) };
    assert_eq!(
        defaults.concurrency.landing.reserve_after_lost_races,
        DEFAULT_RESERVE_AFTER_LOST_RACES
    );
    // A lost race reserves the next slot at least once.
    const { assert!(DEFAULT_RESERVE_AFTER_LOST_RACES > 0) };
    assert_eq!(
        defaults.policies.markdown_autofix.rules,
        vec![MarkdownRule::LfsImageUrl]
    );
    assert_eq!(
        defaults.policies.markdown_autofix.exclude,
        Vec::<String>::new()
    );
    assert!(defaults.policies.forbidden_strings.builtin_rules);
}

//! What:
//!  Controls for the compiled-in policy registry.
//! Why:
//!  Policy IDs,
//!  order and defaults are a stable contract for configuration and JSONL.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(POLICY_REGISTRY.map(p => p.name)).toEqual([...]);
//! ```

/// Import the registry and its lookups from the module under test.
use super::{
    POLICY_REGISTRY,
    PolicyId,
    Severity,
    policy_by_name,
    policy_descriptor,
    policy_runs_on,
    policy_triggers,
    severity_from_name,
    severity_name,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;

/// The registry lists exactly the shipped IDs,
///  built-ins first,
///  in execution order.
#[test]
fn registry_order_and_names_are_stable() {
    let mut names: Vec<&str> = Vec::<&str>::new();
    for descriptor in POLICY_REGISTRY {
        names.push(descriptor.name);
    }
    assert_eq!(
        names,
        vec![
            "require-root",
            "linked-worktree-only",
            "branch-worktree-only",
            "name-description",
            "worktree-place",
            "add-explicit",
            "final-newline",
            "markdown/autofix",
            "mono/forbidden-root-context",
            "mono/dependent-version-bump",
            "mono/changed-package-version-bump",
            "mono/catalog-specifiers",
            "security/forbidden-strings",
            "forced-push",
            "shallow-fetch",
            "real-home",
        ]
    );
}

/// Every policy's default severity is pinned to the `defaultSeverity` of the definition it came from.
/// Those definitions were
///  `package/git-policy/cli/src/policy-engine/{require-root,linked-worktree,branch-worktree,add-explicit,final-newline}-policy.ts`,
/// `package/git-policy/cli/src/optional/markdown-lint/index.ts`,
///  `package/git-policy/cli/src/optional/repository-policy/index.ts`,
/// `package/git-policy/cli/src/optional/repository-policy/dependent-version-bump-policy.ts` and
///  `package/git-policy/cli/src/optional/forbidden-strings/index.ts`,
/// all deleted on 2026-10-13 in `642b6d72cb`,
/// so `git show 642b6d72cb^` holds each.
#[test]
fn every_identity_resolves_to_its_declared_row() {
    // (identity, name, TypeScript defaultSeverity, warnSafe, accepts options, off unless listed)
    let expected: &[(PolicyId, &str, Severity, bool, bool, bool)] = &[
        (
            PolicyId::RequireRoot,
            "require-root",
            Severity::Error,
            false,
            false,
            false,
        ),
        (
            PolicyId::LinkedWorktreeOnly,
            "linked-worktree-only",
            Severity::Error,
            false,
            false,
            false,
        ),
        (
            PolicyId::BranchWorktreeOnly,
            "branch-worktree-only",
            Severity::Error,
            true,
            false,
            false,
        ),
        (
            PolicyId::NameDescription,
            "name-description",
            Severity::Error,
            false,
            false,
            true,
        ),
        (
            PolicyId::WorktreePlace,
            "worktree-place",
            Severity::Error,
            false,
            true,
            true,
        ),
        (
            PolicyId::AddExplicit,
            "add-explicit",
            Severity::Error,
            false,
            false,
            false,
        ),
        (
            PolicyId::FinalNewline,
            "final-newline",
            Severity::Warn,
            true,
            false,
            false,
        ),
        (
            PolicyId::MarkdownAutofix,
            "markdown/autofix",
            Severity::Warn,
            true,
            true,
            true,
        ),
        (
            PolicyId::ForbiddenRootContext,
            "mono/forbidden-root-context",
            Severity::Error,
            true,
            false,
            true,
        ),
        (
            PolicyId::DependentVersionBump,
            "mono/dependent-version-bump",
            Severity::Error,
            false,
            false,
            true,
        ),
        (
            PolicyId::ChangedPackageVersionBump,
            "mono/changed-package-version-bump",
            Severity::Error,
            false,
            false,
            true,
        ),
        (
            PolicyId::CatalogSpecifiers,
            "mono/catalog-specifiers",
            Severity::Error,
            false,
            false,
            true,
        ),
        (
            PolicyId::ForbiddenStrings,
            "security/forbidden-strings",
            Severity::Error,
            false,
            true,
            true,
        ),
        (
            PolicyId::ForcedPush,
            "forced-push",
            Severity::Error,
            false,
            false,
            true,
        ),
        (
            PolicyId::ShallowFetch,
            "shallow-fetch",
            Severity::Error,
            false,
            false,
            false,
        ),
        (
            PolicyId::RealHome,
            "real-home",
            Severity::Error,
            false,
            false,
            false,
        ),
    ];
    assert_eq!(
        expected.len(),
        POLICY_REGISTRY.len(),
        "every registry row is pinned"
    );
    for (id, name, default_severity, warn_safe, accepts_options, off_unless_listed) in
        expected.iter().copied()
    {
        let descriptor = policy_descriptor(id);
        assert_eq!(descriptor.id, id);
        assert_eq!(descriptor.name, name);
        assert_eq!(descriptor.default_severity, default_severity, "{name}");
        assert_eq!(descriptor.warn_safe, warn_safe, "{name}");
        assert_eq!(descriptor.accepts_options, accepts_options, "{name}");
        assert_eq!(descriptor.off_unless_listed, off_unless_listed, "{name}");
        assert_eq!(policy_by_name(name), Some(descriptor));
    }
    // No incumbent default is off. Whether a policy the configuration does not name runs
    // at all is decided by `off_unless_listed`, pinned row by row in the list here.
    for descriptor in POLICY_REGISTRY {
        assert_ne!(
            descriptor.default_severity,
            Severity::Off,
            "{}",
            descriptor.name
        );
    }
    let mut seen: usize = 0;
    for first in POLICY_REGISTRY {
        for second in POLICY_REGISTRY {
            if first.id == second.id || first.name == second.name {
                seen += 1;
            }
        }
    }
    assert_eq!(
        seen,
        POLICY_REGISTRY.len(),
        "identities and names are unique"
    );
}

/// Near-miss spellings never resolve to a shipped policy.
#[test]
fn unknown_policy_names_are_absent() {
    for name in [
        "",
        "Require-Root",
        "require-root ",
        "require",
        "require-root/",
        "forbidden-strings",
        "security/forbidden-strings/extra",
        "../security/forbidden-strings",
        "mono\\forbidden-root-context",
        "mono/catalog-specifier",
        "mono/catalog-specifiers ",
        "Mono/catalog-specifiers",
        "final-newline\0",
    ] {
        assert_eq!(policy_by_name(name), None, "{name:?}");
    }
}

/// Only the three documented words are severities,
///  and each prints back unchanged.
#[test]
fn severities_round_trip_and_reject_other_spellings() {
    for (name, severity) in [
        ("off", Severity::Off),
        ("warn", Severity::Warn),
        ("error", Severity::Error),
    ] {
        assert_eq!(severity_from_name(name), Some(severity));
        assert_eq!(severity_name(severity), name);
    }
    for name in [
        "", "Off", "ERROR", "warning", "err", " error", "error\n", "2",
    ] {
        assert_eq!(severity_from_name(name), None, "{name:?}");
    }
}

/// The five triggers in the order the incumbent declares them.
const ALL: &[Trigger] = &[
    Trigger::PreForward,
    Trigger::PostCommit,
    Trigger::ManualPush,
    Trigger::DirectCheck,
    Trigger::DirectFix,
];

/// Every shipped policy declares exactly the incumbent definition's triggers.
#[test]
fn every_policy_declares_the_incumbent_triggers() {
    let expected: &[(PolicyId, &[Trigger])] = &[
        (
            PolicyId::RequireRoot,
            &[Trigger::PreForward, Trigger::DirectCheck],
        ),
        (PolicyId::LinkedWorktreeOnly, &[Trigger::PreForward]),
        (PolicyId::BranchWorktreeOnly, &[Trigger::PreForward]),
        (PolicyId::NameDescription, &[Trigger::PreForward]),
        (PolicyId::WorktreePlace, &[Trigger::PreForward]),
        (PolicyId::AddExplicit, &[Trigger::PreForward]),
        (PolicyId::FinalNewline, ALL),
        (PolicyId::MarkdownAutofix, ALL),
        (
            PolicyId::ForbiddenRootContext,
            &[Trigger::PreForward, Trigger::DirectCheck],
        ),
        (
            PolicyId::DependentVersionBump,
            &[
                Trigger::PreForward,
                Trigger::DirectCheck,
                Trigger::DirectFix,
            ],
        ),
        (PolicyId::ChangedPackageVersionBump, &[Trigger::PreForward]),
        (
            PolicyId::CatalogSpecifiers,
            &[
                Trigger::PreForward,
                Trigger::PostCommit,
                Trigger::ManualPush,
                Trigger::DirectCheck,
            ],
        ),
        (
            PolicyId::ForbiddenStrings,
            &[
                Trigger::PreForward,
                Trigger::PostCommit,
                Trigger::ManualPush,
                Trigger::DirectCheck,
            ],
        ),
        (PolicyId::ForcedPush, &[Trigger::PreForward]),
        (PolicyId::ShallowFetch, &[Trigger::PreForward]),
        (PolicyId::RealHome, &[Trigger::PreForward]),
    ];
    assert_eq!(expected.len(), POLICY_REGISTRY.len());
    for (index, (id, triggers)) in expected.iter().enumerate() {
        assert_eq!(POLICY_REGISTRY[index].id, *id, "registry order");
        assert_eq!(policy_triggers(*id), *triggers, "{id:?}");
        for &trigger in ALL {
            assert_eq!(
                policy_runs_on(*id, trigger),
                triggers.contains(&trigger),
                "{id:?} {trigger:?}"
            );
        }
    }
}

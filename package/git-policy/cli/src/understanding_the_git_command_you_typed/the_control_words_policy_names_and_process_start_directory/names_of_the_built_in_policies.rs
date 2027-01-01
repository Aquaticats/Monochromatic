//! What:
//!  The fixed registry of policies compiled into the native wrapper,
//!  and the lifecycle points each shipped policy declares.
//! Why:
//!  Repository JSONC can only tune shipped policies;
//!  it can never name code to run,
//!  and the engine skips a policy at every point it does not declare.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const POLICY_REGISTRY = [{ name: 'require-root', defaultSeverity: 'error', ... }] as const;
//! ```

/// The lifecycle points the shipped policies run at.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;

/// What:
///  `enum Severity` is a closed set of three named values.
///       `#[derive(...)]` asks the compiler to generate copying,
///  printing and `==`.
/// Why:
///   A closed set makes an unhandled severity a compile error,
///  unlike a free string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Severity = 'off' | 'warn' | 'error';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// The policy does not run.
    Off,
    /// Findings are reported without blocking the Git command.
    Warn,
    /// Findings block the Git command.
    Error,
}

/// What:
///  One variant per shipped policy;
///  the variant is the policy's identity in Rust.
/// Why:
///   Typed identities let options and settings be looked up without string comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PolicyId = 'require-root' | 'linked-worktree-only' | ... | 'security/forbidden-strings';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyId {
    /// `require-root`:
    ///  repository-root working directory requirement.
    RequireRoot,
    /// `linked-worktree-only`:
    ///  destructive commands stay in linked worktrees.
    LinkedWorktreeOnly,
    /// `branch-worktree-only`:
    ///  branch creation goes through `git worktree add`.
    BranchWorktreeOnly,
    /// `name-description`:
    ///  a new branch or worktree name must describe its work.
    NameDescription,
    /// `worktree-place`:
    ///  a worktree is added or moved only under the repository's place.
    WorktreePlace,
    /// `add-explicit`:
    ///  bulk staging patterns are rejected.
    AddExplicit,
    /// `final-newline`:
    ///  text candidates end with one line feed.
    FinalNewline,
    /// `markdown/autofix`:
    ///  commit-time Markdown normalization.
    MarkdownAutofix,
    /// `mono/forbidden-root-context`:
    ///  no root `CONTEXT.md` enters a commit.
    ForbiddenRootContext,
    /// `mono/dependent-version-bump`:
    ///  dependent package versions follow a bumped package.
    DependentVersionBump,
    /// `mono/changed-package-version-bump`:
    ///  a changed registry package version rises on main.
    ChangedPackageVersionBump,
    /// `mono/catalog-specifiers`:
    ///  every dependency in a package manifest is a catalog or workspace reference.
    CatalogSpecifiers,
    /// `security/forbidden-strings`:
    ///  candidate bytes are scanned by the bundled scanner.
    ForbiddenStrings,
    /// `forced-push`:
    ///  a push that forces `main` is refused.
    ForcedPush,
    /// `shallow-fetch`:
    ///  a fetch or pull that would make a repository with linked worktrees shallow is refused.
    ShallowFetch,
    /// `real-home`:
    ///  a repository whose wrapper state lives under this account's home is refused from another home.
    RealHome,
}

/// What:
///  `struct PolicyDescriptor` is one registry row.
///       `&'static str` is a borrowed string baked into the executable for its whole run
///       (`'static` is that "lives forever" lifetime).
///  Sibling:
///  `String`,
///  an owned copy.
///       `bool` is `true`/`false`,
///  exactly TS `boolean`.
/// Why:
///   Registry text is compiled in and never changes,
///  so borrowing forever is free,
///       while `String` would allocate at startup for no gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PolicyDescriptor = { id: PolicyId; name: string; defaultSeverity: Severity;
///   warnSafe: boolean; acceptsOptions: boolean; offUnlessListed: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PolicyDescriptor {
    /// Typed identity used by Rust callers.
    pub id: PolicyId,
    /// Stable configuration key and JSONL `policyId`.
    pub name: &'static str,
    /// The incumbent policy definition's `defaultSeverity`.
    ///  A built-in policy the repository configuration does not name runs at this severity.
    pub default_severity: Severity,
    /// Whether `warn` keeps the policy's protection (an unsafe `warn` earns a warning event).
    pub warn_safe: bool,
    /// Whether the `["severity", { ... }]` form is accepted for this policy.
    pub accepts_options: bool,
    /// Whether the policy runs only where `monochromatic-git-policy-cli.config.jsonc` names it.
    ///  The four policies that plugins used to provide are off everywhere else,
    ///  with or without a configuration file (decided 2026-10-05).
    ///  `mono/catalog-specifiers`,
    /// added afterwards,
    /// is optional the same way,
    /// so a configuration that does not name it behaves as it did before the policy shipped.
    pub off_unless_listed: bool,
}

/// What:
///  `pub const POLICY_REGISTRY: &[PolicyDescriptor]` is a compiled-in,
///  read-only list.
///       `&[T]` is a borrowed view of an array;
///  siblings are `Vec<T>` (owned,
///  growable) and `[T; N]` (fixed length in the type).
/// Why:
///   Execution and configuration order must be identical on every run;
///  a borrowed constant needs no allocation and cannot be reordered at runtime.
///       Every default is the incumbent policy definition's own `defaultSeverity`.
///       The four formerly plugin-provided policies,
/// and `mono/catalog-specifiers`,
/// are additionally off unless the repository configuration names them,
///  because the incumbent only ran them in repositories whose configuration registered their plugin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const POLICY_REGISTRY: readonly PolicyDescriptor[] = [ ... ];
/// ```
pub const POLICY_REGISTRY: &[PolicyDescriptor] = &[
    PolicyDescriptor {
        id: PolicyId::RequireRoot,
        name: "require-root",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: false,
    },
    PolicyDescriptor {
        id: PolicyId::LinkedWorktreeOnly,
        name: "linked-worktree-only",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: false,
    },
    PolicyDescriptor {
        id: PolicyId::BranchWorktreeOnly,
        name: "branch-worktree-only",
        default_severity: Severity::Error,
        warn_safe: true,
        accepts_options: false,
        off_unless_listed: false,
    },
    // `warn_safe` is `false`: a `warn` lets a name nobody can read into the repository, so it earns the
    // unsafe-`warn` notice. `off_unless_listed` is `true`: the owner's answer of 2026-12-02 chose "Error, where
    // listed", so a repository that does not list this policy gets no check and the same command runs
    // (doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md,
    // "Issue 574: the name policy is an error where a repository lists it").
    PolicyDescriptor {
        id: PolicyId::NameDescription,
        name: "name-description",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: true,
    },
    // `warn_safe` is `false`: a `warn` lets a worktree stand outside the place, so it earns the unsafe-`warn` notice.
    // `off_unless_listed` is `true`: a repository that does not list this policy refuses nothing, as the owner chose on
    // 2026-11-30 (doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md,
    // "The shape of the worktree rule (issue 6313)").
    PolicyDescriptor {
        id: PolicyId::WorktreePlace,
        name: "worktree-place",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: true,
        off_unless_listed: true,
    },
    PolicyDescriptor {
        id: PolicyId::AddExplicit,
        name: "add-explicit",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: false,
    },
    PolicyDescriptor {
        id: PolicyId::FinalNewline,
        name: "final-newline",
        default_severity: Severity::Warn,
        warn_safe: true,
        accepts_options: false,
        off_unless_listed: false,
    },
    PolicyDescriptor {
        id: PolicyId::MarkdownAutofix,
        name: "markdown/autofix",
        default_severity: Severity::Warn,
        warn_safe: true,
        accepts_options: true,
        off_unless_listed: true,
    },
    PolicyDescriptor {
        id: PolicyId::ForbiddenRootContext,
        name: "mono/forbidden-root-context",
        default_severity: Severity::Error,
        warn_safe: true,
        accepts_options: false,
        off_unless_listed: true,
    },
    PolicyDescriptor {
        id: PolicyId::DependentVersionBump,
        name: "mono/dependent-version-bump",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: true,
    },
    PolicyDescriptor {
        id: PolicyId::ChangedPackageVersionBump,
        name: "mono/changed-package-version-bump",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: true,
    },
    // `warn_safe` is `false`: a `warn` lets a literal version into the commit, so it earns the unsafe-`warn` notice
    // (as `mono/dependent-version-bump` and `security/forbidden-strings` do), unlike a policy whose `warn` still fixes.
    PolicyDescriptor {
        id: PolicyId::CatalogSpecifiers,
        name: "mono/catalog-specifiers",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: true,
    },
    PolicyDescriptor {
        id: PolicyId::ForbiddenStrings,
        name: "security/forbidden-strings",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: true,
        off_unless_listed: true,
    },
    // `warn_safe` is `false`: a `warn` lets a forced push rewrite `main`, so it earns the unsafe-`warn` notice.
    // `off_unless_listed` is `true`: a repository that does not list the policy refuses nothing, as every policy
    // added after the original built-ins runs only where listed.
    PolicyDescriptor {
        id: PolicyId::ForcedPush,
        name: "forced-push",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: true,
    },
    // `warn_safe` is `false`: a `warn` lets one worktree cut the history of all, so it earns the unsafe-`warn` notice.
    // `off_unless_listed` is `false`: issue 7298 asks for the refusal in every repository with linked worktrees,
    // listed or not.
    PolicyDescriptor {
        id: PolicyId::ShallowFetch,
        name: "shallow-fetch",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: false,
    },
    // `warn_safe` is `false`: a `warn` lets the command serve a repository of this account from another home,
    // so it earns the unsafe-`warn` notice.
    // `off_unless_listed` is `false`: issue 7386 asks for the refusal in every repository, listed or not.
    PolicyDescriptor {
        id: PolicyId::RealHome,
        name: "real-home",
        default_severity: Severity::Error,
        warn_safe: false,
        accepts_options: false,
        off_unless_listed: false,
    },
];

/// What:
///  Find a registry row by its configuration key.
///       `Option<T>` is Rust's "value or nothing":
///  `Some(row)` or `None`.
///       `&'static PolicyDescriptor` borrows a row that lives as long as the program.
/// Why:
///   An unknown policy ID must be reported,
///  never treated as a new policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function policyByName(name: string): PolicyDescriptor | undefined;
/// ```
pub fn policy_by_name(name: &str) -> Option<&'static PolicyDescriptor> {
    // What: `usize` is the index type of every Rust list (siblings `u32`, `i64`);
    //       `&POLICY_REGISTRY[index]` borrows one row without copying it.
    // Why:  Ten rows make a linear scan cheaper than building a map, and an indexed
    //       `while` loop needs no callback to stop at the first match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < POLICY_REGISTRY.length; index += 1) { ... }
    // ```
    let mut index: usize = 0;
    while index < POLICY_REGISTRY.len() {
        let descriptor: &PolicyDescriptor = &POLICY_REGISTRY[index];
        index += 1;
        if descriptor.name == name {
            // What: `Some(descriptor)` wraps the found row in the "present" variant.
            // Why:  The caller must handle absence explicitly; there is no `undefined`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return descriptor;
            // ```
            return Some(descriptor);
        }
    }
    // `None` is the "absent" variant: no shipped policy has this name.
    return None;
}

/// What:
///  Find the registry row for a typed identity.
/// Why:
///   Callers holding a `PolicyId` need its name,
///  default and warn-safety.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function policyDescriptor(id: PolicyId): PolicyDescriptor;
/// ```
pub fn policy_descriptor(id: PolicyId) -> &'static PolicyDescriptor {
    // `for descriptor in POLICY_REGISTRY` borrows each row in order; no index is needed
    // because the row itself is returned, not wrapped in `Some(...)`.
    for descriptor in POLICY_REGISTRY {
        if descriptor.id == id {
            return descriptor;
        }
    }
    // What: `unreachable!` stops the program with this message if ever executed.
    //       The `!` marks a macro (compiler-expanded code), not negation.
    // Why:  Every `PolicyId` variant has a row; the registry test proves it, so
    //       reaching here means the registry itself was edited incorrectly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error('unreachable: every PolicyId has a registry row');
    // ```
    unreachable!("every PolicyId variant has a POLICY_REGISTRY row");
}

/// What:
///  Translate a configuration word into a typed severity.
/// Why:
///   Only the three documented spellings are settings;
///  anything else is an error the caller reports with the offending key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function severityFromName(name: string): Severity | undefined;
/// ```
pub fn severity_from_name(name: &str) -> Option<Severity> {
    if name == "off" {
        return Some(Severity::Off);
    }
    if name == "warn" {
        return Some(Severity::Warn);
    }
    if name == "error" {
        return Some(Severity::Error);
    }
    return None;
}

/// What:
///  Translate a typed severity back to its configuration and JSONL spelling.
/// Why:
///   Events and diagnostics print the same words the configuration accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function severityName(severity: Severity): string;
/// ```
pub fn severity_name(severity: Severity) -> &'static str {
    if severity == Severity::Off {
        return "off";
    }
    if severity == Severity::Warn {
        return "warn";
    }
    return "error";
}

/// What:
///  Every trigger.
///  `&[Trigger]` is a borrowed,
///  read-only list (siblings:
///  `Vec<T>`,
///       owned and growable;
///  `[T; N]`,
///  fixed length in the type).
/// Why:
///   Two shipped policies check content at every lifecycle point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVERY_TRIGGER = ['pre-forward', 'post-commit', 'manual-push', 'direct-check', 'direct-fix'] as const;
/// ```
const EVERY_TRIGGER: &[Trigger] = &[
    Trigger::PreForward,
    Trigger::PostCommit,
    Trigger::ManualPush,
    Trigger::DirectCheck,
    Trigger::DirectFix,
];

/// What:
///  The triggers a shipped policy declares,
///  copied from the incumbent definitions.
/// Why:
///   The engine skips a policy at every other lifecycle point,
///  exactly as the incumbent's stage did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function policyTriggers(id: PolicyId): readonly PolicyTrigger[];
/// ```
pub fn policy_triggers(id: PolicyId) -> &'static [Trigger] {
    // `|` joins patterns that share one arm; `&[...]` is a list baked into the program.
    match id {
        PolicyId::RequireRoot | PolicyId::ForbiddenRootContext => {
            return &[Trigger::PreForward, Trigger::DirectCheck];
        }
        PolicyId::LinkedWorktreeOnly
        | PolicyId::BranchWorktreeOnly
        | PolicyId::NameDescription
        | PolicyId::WorktreePlace
        | PolicyId::AddExplicit => {
            return &[Trigger::PreForward];
        }
        PolicyId::FinalNewline | PolicyId::MarkdownAutofix => return EVERY_TRIGGER,
        PolicyId::DependentVersionBump => {
            return &[
                Trigger::PreForward,
                Trigger::DirectCheck,
                Trigger::DirectFix,
            ];
        }
        PolicyId::ChangedPackageVersionBump => return &[Trigger::PreForward],
        // Content policies that check what is committed, pushed or named, and fix nothing, run at the
        // same points: a manifest edited and committed, a landed commit, a push, and `check`.
        PolicyId::CatalogSpecifiers | PolicyId::ForbiddenStrings => {
            return &[
                Trigger::PreForward,
                Trigger::PostCommit,
                Trigger::ManualPush,
                Trigger::DirectCheck,
            ];
        }
        PolicyId::ForcedPush | PolicyId::ShallowFetch | PolicyId::RealHome => {
            return &[Trigger::PreForward];
        }
    }
}

/// What:
///  Whether a policy declares a trigger.
///  `bool` is true or false.
/// Why:
///   The stage asks this once per policy before anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runs = policy.triggers.includes(trigger);
/// ```
pub fn policy_runs_on(
    id: PolicyId,
    trigger: Trigger,
) -> bool {
    // `.contains(&trigger)` borrows the trigger for the lookup.
    return policy_triggers(id).contains(&trigger);
}

/// What:
///  `#[cfg(test)]` compiles the next item only for `cargo test`;
///       `#[path = "..."]` names the sibling file holding the module body.
/// Why:
///   Registry controls stay out of the release executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // policy_registry.unit.test.ts lives beside this file.
/// ```
#[cfg(test)]
#[path = "names_of_the_built_in_policies_tests.rs"]
mod tests;

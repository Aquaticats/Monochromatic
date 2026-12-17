//! What:
//!  The shipped policies as the engine sees them:
//!  one check per policy,
//!  built from the pure rule cores and the repository facts they ask for.
//! Why:
//!  The engine owns order,
//!  severity and stopping;
//!  the rule cores own decisions from arguments;
//!  this module joins them and fetches a repository fact only when a core asks.
//!  The content policies read the lifecycle's candidates:
//!  they report nothing
//!      where a lifecycle has none.
//!  The Markdown policy checks the candidates it is given with the native Markdown linter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = await policy.check({ context });
//! ```

/// The add-explicit rule core,
///  its question and the measurement it reads.
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::{
    BULK_ADD_CODE,
    StagedSelection,
    add_explicit_question,
    decide_add_explicit,
    pathspec_spellings,
};
/// The require-root rule core.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    NOT_AT_ROOT_CODE,
    RequireRootDecision,
    RequireRootFacts,
    RequireRootVerdict,
    decide_require_root,
    resolve_require_root,
};
/// The dependent-version check over the candidate state.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_dependent_version::{
    DependentCheck,
    check_dependent_version,
};
/// The changed-package version check over the candidate state on main.
use crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_changed_package_version::check_changed_package_version;
/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent module",
///  where every sibling file of this crate is declared.
/// Why:
///   Each check combines one rule core with the facts interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decideRequireRoot, resolveRequireRoot } from './rule_require_root.ts';
/// ```
/// The tool-cache entries exempt from the linked-worktree enforcement.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
/// The guarded decision about the command Git will really run,
/// alias expansion included.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::{
    GuardedForwarded,
    decide_guarded_forwarded,
};
/// The Markdown autofix check,
///  its state and the linter the executable gives it.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter::embedded_linter;
use crate::running_every_check_in_order::fixing_markdown_in_process::policy_markdown::{
    MarkdownState,
    check_markdown,
    markdown_state,
};
/// The branch-worktree-only check,
/// one policy of its own file.
use crate::running_every_check_in_order::the_built_in_policies::policy_branch_worktree::check_branch_worktree;
/// The optional catalog-specifier check over candidates.
use crate::running_every_check_in_order::the_built_in_policies::policy_catalog_specifiers::check_catalog_specifiers;
/// What the lifecycle offers content policies,
///  and its prepared candidates.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// The engine's check interface,
///  findings and outcomes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyChecks,
    PolicyOutcome,
};
/// The built-in final-newline check over candidates.
use crate::running_every_check_in_order::the_built_in_policies::policy_final_newline::check_final_newline;
/// The forbidden-strings check,
///  its settings and its scanner.
use crate::running_every_check_in_order::the_built_in_policies::policy_forbidden_strings_scanner::{ScannerSettings, ScannerState, default_scanner_settings, unloaded_scanner};
use crate::running_every_check_in_order::the_built_in_policies::policy_forbidden_strings::check_forbidden_strings;
/// The name-description check,
/// one policy of its own file.
use crate::running_every_check_in_order::the_built_in_policies::policy_name_description::check_name_description;
/// The forced-push check,
/// one policy of its own file.
use crate::running_every_check_in_order::the_built_in_policies::policy_forced_push::{
    PushProbe,
    check_forced_push,
};
/// The worktree-place check and the place its settings name.
use crate::running_every_check_in_order::the_built_in_policies::policy_worktree_place::check_worktree_place;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::WorktreePlaceOptions;
/// The typed policy identities.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
/// The optional root-context check over candidates.
use crate::running_every_check_in_order::the_built_in_policies::policy_root_context::check_root_context;
/// The lifecycle points.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// The three answers the checks of this folder give,
/// which the policies below and the checks below share.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    fact_unavailable,
    rejected,
};
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Where a command runs,
///  and the directory Git works in.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::{
    RepositoryLocation,
    effective_directory,
};
/// The worktree's top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   The command's arguments are kept exactly as Git will receive them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The shipped policies over one invocation.
///  `<F: RepositoryFacts>` says the record works with any one type `F` that provides the facts interface,
///  chosen where the record is built:
///  real Git in the executable,
///  a script in tests.
/// Why:
///   Holding the provider by value keeps its remembered answers and its query count
///       for the whole invocation,
///  and lets a test read them back afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShippedChecks<F extends RepositoryFacts> = { facts: F; arguments: string[]; candidates: LifecycleContent; allowedWorktreeDirs: string[]; content: ContentState; markdown: MarkdownState };
/// ```
pub struct ShippedChecks<F: RepositoryFacts> {
    /// Whether a pass may propose corrections that its caller applies;
    /// the commit path's convergence sets it.
    pub can_apply_patches: bool,
    /// Whether the forwarded command is `git commit`,
    ///  which adds a policy's new paths to itself.
    ///  The commit transaction sets it;
    ///  `git add` and every other forwarded command keep it false,
    ///  because they apply no correction.
    pub forwards_commit: bool,
    /// The real index a landing writes,
    ///  when this lifecycle may add a path to what it lands.
    ///  The commit transaction names the snapshot it read at invocation;
    ///  every other lifecycle names none.
    pub real_index: Option<std::path::PathBuf>,
    /// Where repository facts come from.
    pub facts: F,
    /// The command's arguments without wrapper controls;
    ///  for a direct command,
    ///  the Git global options written before `monochromatic-git-policy-cli`.
    pub arguments: Vec<OsString>,
    /// What the lifecycle offers content policies.
    pub(crate) candidates: LifecycleContent,
    /// Tool-cache directories exempt from linked-worktree enforcement.
    pub allowed_worktree_dirs: Vec<ToolCacheDirectory>,
    /// The limits of the folder of saved copies,
    /// from `discardedCopies` in `monochromatic-git-policy-cli.config.jsonc`.
    pub discarded_limits: crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits,
    /// The candidates once a content policy prepared them,
    ///  shared by every later one.
    pub(crate) content: ContentState,
    /// Where the forbidden-strings rules come from:
    ///  options and environment.
    pub scanner_settings: ScannerSettings,
    /// The forbidden-strings scanner once loaded,
    ///  shared by every later scan.
    pub scanner: ScannerState,
    /// The Markdown autofix policy's options,
    ///  linter and exclude patterns.
    pub markdown: MarkdownState,
    /// The worktree-place policy's options.
    pub(crate) worktree_place: WorktreePlaceOptions,
    /// Plain notices the checks produced for the person (the place a clean's saved repository went),
    /// shown before Git runs.
    pub notices: Vec<String>,
    /// What stood outside the worktree where this command writes,
    ///  recorded before Git runs so the notice after it names only what Git overwrote.
    pub(crate) outside_overwritten_watch:
        Option<Vec<crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry>>,
    /// The guarded decision about the command Git will run,
    ///  once it has been asked for;
    ///  the guard,
    ///  the escape record and the fixed transforms read this one answer,
    /// so the expansion an alias names is the command all three see.
    pub forwarded: Option<GuardedForwarded>,
    /// The environment the invocation was started with;
    ///  the guard needs its `PATH` to see that Git runs an installed
    ///  external command instead of an alias of that name.
    pub environment: Vec<(OsString, OsString)>,
    /// The directory this command was started in,
    ///  read once by the executable's entry;
    ///  the guard resolves a relative `PATH` entry there,
    ///  a `!` alias reads its shell's directory from there,
    ///  and a `worktree add` or `remove` reads its destination from there.
    ///  A caller that starts elsewhere names that directory instead.
    pub start_directory: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
    /// The branches the push's destination reported,
    ///  when this invocation discovered the push's updates;
    ///  the LFS upload plan answers the tracking refs' question from them,
    ///  so a typed push opens no connection of its own for it.
    pub push_destination:
        Option<crate::uploading_large_files::reading_what_a_push_would_upload::lfs_destination_confirms_tracking_refs::DestinationHeads>,
    /// What:
    ///  The dry-run probe the forced-push policy asks for the destination refs;
    ///  the wrapped-command lifecycle installs it
    ///  because the policy folder never uses the push folder.
    /// Why:
    ///  A lifecycle that installs no probe still lets a force push run with one notice.
    pub(crate) push_probe: Option<PushProbe>,
}

/// What:
///  The shipped checks for one invocation,
///  with no candidates yet prepared.
///       `<F: RepositoryFacts>` accepts any facts provider.
///       `&StartDirectory` borrows the directory this command was started in.
/// Why:
///   Every lifecycle builds its checks the same way;
///  it only chooses what the content policies may read.
///  The directory is a parameter and not a field a caller remembers to set:
///  a check that resolves a relative path against nothing,
///  because nobody named the directory,
///  would answer differently from the command it decides about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shippedChecks(facts, args, candidates, allowedWorktreeDirs, start): ShippedChecks;
/// ```
pub fn shipped_checks<F: RepositoryFacts>(
    facts: F,
    arguments: Vec<OsString>,
    candidates: LifecycleContent,
    allowed_worktree_dirs: Vec<ToolCacheDirectory>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> ShippedChecks<F> {
    return ShippedChecks {
        can_apply_patches: false,
        forwards_commit: false,
        real_index: None,
        facts,
        arguments,
        candidates,
        allowed_worktree_dirs,
        discarded_limits: crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits::default(),
        content: ContentState::new(),
        scanner_settings: default_scanner_settings(),
        scanner: unloaded_scanner(),
        // The linter is linked in, so it needs nothing from the invocation's environment and is ready at once.
        markdown: markdown_state(Box::new(embedded_linter())),
        worktree_place: crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::PolicyConfig::defaults().worktree_place,
        notices: Vec::new(),
        outside_overwritten_watch: None,
        forwarded: None,
        environment: Vec::new(),
        // `.clone()` copies the directory, so a checks value outlives the read that named it.
        start_directory: start.clone(),
        push_destination: None,
        push_probe: None,
    };
}

/// What:
///  The guarded decision about the command Git will run,
///  asked once per invocation.
///  `<F: RepositoryFacts>` accepts any facts provider.
/// Why:
///   An alias makes the word on the command line differ from the command Git runs;
///  the guard refuses on the expansion,
///  the fixed transforms add their tokens to the same expansion,
///  and that expansion is what the wrapper forwards.
///  Resolving once keeps one reading of the alias for all three,
///  and a built-in word needs no configuration read and no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guardedForwarded(checks): { decision; args } {
///   return checks.forwarded ??= decideGuardedForwarded(checks.facts.transactionContext(), checks.arguments);
/// }
/// ```
pub fn guarded_forwarded<F: RepositoryFacts>(checks: &mut ShippedChecks<F>) -> GuardedForwarded {
    // `if let Some(known) = &checks.forwarded` borrows the remembered answer when there is one.
    if let Some(known) = &checks.forwarded {
        return known.clone();
    }
    let decided: GuardedForwarded = decide_guarded_forwarded(
        &checks.facts.transaction_context(),
        checks.environment.as_slice(),
        checks.arguments.as_slice(),
        checks.start_directory.path(),
    );
    checks.forwarded = Some(decided.clone());
    return decided;
}

/// What:
///  The require-root check.
///  `&mut dyn RepositoryFacts` lends "any facts provider" for
///       writing (`dyn` means the concrete type is chosen at run time,
///  like a TS interface value);
///  `&[OsString]` borrows the arguments.
/// Why:
///   A forwarded command is first judged by its arguments,
///  because many commands are exempt.
///  A direct check has no Git command whose exemption could apply.
///  The root
///       and the directory both come from Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkRequireRoot(facts: RepositoryFacts, args: string[], trigger: PolicyTrigger): Promise<PolicyOutcome>;
/// ```
fn check_require_root(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
    trigger: Trigger,
) -> PolicyOutcome {
    // `&[]` is an empty flag list: wrapper controls were removed before this point.
    if trigger == Trigger::PreForward
        && decide_require_root(arguments, &[]) != RequireRootDecision::NeedsRepositoryRoot
    {
        return clean();
    }
    // `match` unpacks the answer; `Ok`/`Err` are the success/failure variants.
    let location: RepositoryLocation = match facts.location() {
        Ok(found) => found,
        Err(message) => return fact_unavailable(message),
    };
    // `let Some(x) = ... else { ... };` unwraps the top level or returns: no worktree, no root.
    let Some(root) = worktree_root(&location.identity) else {
        return clean();
    };
    let measured: RequireRootFacts = RequireRootFacts {
        effective_directory: effective_directory(root, location.prefix.as_slice()),
        // `Some(x)` is the "present" case; `.to_path_buf()` copies the borrowed path.
        repository_root: Some(root.to_path_buf()),
    };
    // `&measured` lends the measurements read-only.
    match resolve_require_root(&measured) {
        RequireRootVerdict::Pass => return clean(),
        RequireRootVerdict::NotAtRoot(violation) => {
            return rejected(NOT_AT_ROOT_CODE, violation.message);
        }
    }
}

/// What:
///  The add-explicit check.
/// Why:
///   A flag stages every changed path whatever the repository holds,
///  while a pathspec is judged by what Git says it selects,
///  so the question is asked first and the measurement only when one is needed.
///  A measurement that cannot be made lets the command through with one line,
///  because the guard may never stop a command it could not judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAddExplicit(facts, args, notices): PolicyOutcome;
/// ```
fn check_add_explicit(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
    notices: &mut Vec<String>,
) -> PolicyOutcome {
    // `let Some(x) = ... else { ... };` unwraps the question or returns when nothing stages in bulk.
    let Some(question) = add_explicit_question(arguments) else {
        return clean();
    };
    let spellings: Vec<OsString> = pathspec_spellings(&question);
    // `Option<StagedSelection>` is "the measurement, or nothing when it could not be made".
    let mut measured: Option<StagedSelection> = None;
    if !spellings.is_empty() {
        // `match` unpacks the answer; `Ok`/`Err` are the success/failure variants.
        match facts.staged_selection(spellings) {
            Ok(selection) => measured = Some(selection),
            Err(reason) => {
                notices.push(format!(
                    "monochromatic-git-policy-cli: could not check whether this git add stages the whole \
                     repository, so the command runs unchanged: {reason}\n"
                ));
            }
        }
    }
    // `.as_ref()` lends the measurement as an optional borrowed one.
    match decide_add_explicit(&question, measured.as_ref()) {
        Some(message) => return rejected(BULK_ADD_CODE, message),
        None => return clean(),
    }
}

/// What:
///  `impl<F: RepositoryFacts> PolicyChecks for ShippedChecks<F>` provides the engine's
///       interface for the shipped policies,
///  for any facts provider `F`.
/// Why:
///   One `match` over the typed policy identity is the whole registry of behavior:
///       the compiler refuses a policy without a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// check(policy: PolicyId, trigger: PolicyTrigger): Promise<PolicyOutcome> { switch (policy) { /* ... */ } }
/// ```
impl<F: RepositoryFacts> PolicyChecks for ShippedChecks<F> {
    /// What:
    ///  The outcome of one policy at one lifecycle point.
    /// Why:
    ///   Each arm calls the one check that owns the policy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// check(policy: PolicyId, trigger: PolicyTrigger): PolicyOutcome;
    /// ```
    fn check(
        &mut self,
        policy: PolicyId,
        trigger: Trigger,
    ) -> PolicyOutcome {
        // `&mut self.facts` lends the provider for writing; `.as_slice()` lends a list.
        match policy {
            PolicyId::RequireRoot => {
                return check_require_root(&mut self.facts, self.arguments.as_slice(), trigger);
            }
            PolicyId::LinkedWorktreeOnly => {
                let forwarded: GuardedForwarded = guarded_forwarded(self);
                return crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree::check_linked_worktree(
                    &mut self.facts,
                    &forwarded,
                    self.allowed_worktree_dirs.as_slice(),
                    self.discarded_limits,
                    &mut self.notices,
                    &mut self.outside_overwritten_watch,
                    self.start_directory.path(),
                );
            }
            PolicyId::BranchWorktreeOnly => {
                return check_branch_worktree(&mut self.facts, self.arguments.as_slice());
            }
            PolicyId::NameDescription => {
                return check_name_description(self.arguments.as_slice());
            }
            PolicyId::WorktreePlace => {
                return check_worktree_place(
                    &mut self.facts,
                    &self.worktree_place,
                    self.arguments.as_slice(),
                    self.start_directory.path(),
                );
            }
            PolicyId::AddExplicit => {
                return check_add_explicit(
                    &mut self.facts,
                    self.arguments.as_slice(),
                    &mut self.notices,
                );
            }
            PolicyId::FinalNewline => {
                return check_final_newline(
                    &mut self.content,
                    &self.candidates,
                    &mut self.facts,
                    trigger,
                    self.can_apply_patches,
                );
            }
            PolicyId::ForbiddenRootContext => {
                return check_root_context(&mut self.content, &self.candidates, &mut self.facts);
            }
            PolicyId::MarkdownAutofix => {
                return check_markdown(
                    &mut self.content,
                    &self.candidates,
                    &mut self.facts,
                    &mut self.markdown,
                    trigger,
                    self.can_apply_patches,
                );
            }
            PolicyId::DependentVersionBump => {
                return check_dependent_version(DependentCheck {
                    content: &mut self.content,
                    lifecycle: &self.candidates,
                    facts: &mut self.facts,
                    trigger,
                    forwards_commit: self.forwards_commit,
                    real_index: self.real_index.as_deref(),
                });
            }
            PolicyId::ChangedPackageVersionBump => {
                return check_changed_package_version(
                    crate::running_every_check_in_order::checking_version_bumps_in_a_commit::policy_changed_package_version::ChangedPackageCheck {
                        content: &mut self.content,
                        lifecycle: &self.candidates,
                        facts: &mut self.facts,
                        trigger,
                        forwards_commit: self.forwards_commit,
                        real_index: self.real_index.as_deref(),
                    },
                );
            }
            PolicyId::CatalogSpecifiers => {
                return check_catalog_specifiers(
                    &mut self.content,
                    &self.candidates,
                    &mut self.facts,
                );
            }
            PolicyId::ForbiddenStrings => {
                return check_forbidden_strings(
                    &mut self.content,
                    &self.candidates,
                    &mut self.facts,
                    &self.scanner_settings,
                    &mut self.scanner,
                );
            }
            PolicyId::ForcedPush => {
                let forwarded: GuardedForwarded = guarded_forwarded(self);
                return check_forced_push(
                    &mut self.facts,
                    forwarded.effective_word.as_slice(),
                    forwarded.decided_region.as_slice(),
                    self.environment.as_slice(),
                    self.start_directory.path(),
                    &mut self.notices,
                    self.push_probe,
                );
            }
        }
    }
}

/// Per-policy outcomes and lazy fact use stay out of the release executable.
#[cfg(test)]
#[path = "the_list_of_shipped_checks_tests.rs"]
mod tests;

/// The registry keeps naming its dependent-version check from wherever it stands;
/// never in the release build.
#[cfg(test)]
#[path = "policy_checks_registry_names_its_check_tests.rs"]
mod registry_names_its_check_tests;

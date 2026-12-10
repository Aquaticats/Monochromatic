//! What:
//!  The optional `markdown/autofix` policy:
//!  every Markdown candidate the lifecycle
//!       offers is passed through `monochromatic-lint --fix` with the policy's rules;
//!  a
//!       changed source is reported,
//!  and corrected on `git monochromatic-git-policy-cli fix`,
//!  and each finding
//!       the fixes leave is reported as it is.
//! Why:
//!  The policy's rules are the wrapper's established ones:
//!  deleted files,
//!  symbolic links and submodules are skipped,
//!      and so are excluded paths before any linter starts and contents that are not UTF-8;
//!      candidates are linted one at a time,
//!  in candidate order;
//!  the codes and words of
//!      both findings are kept.
//!  One thing differs by design:
//!  the extension test is the
//!      linter's own (`.md` and `.mdx`,
//!  exact case),
//!  so no file is sent that the linter
//!      refuses.
//!  The autofix finding keeps the wrapper's established words,
//!  which name the linter
//!      `monochromatic-lint`,
//!  so the message a reader or a test matches does not move with the
//!      wrapper's own name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = await rewriteCandidates({ rules, exclude, repositoryRoot, canApplyPatches, candidates });
//! ```

/// Import the candidate's mode,
///  which decides whether it is a file of text.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// Import the candidate's change kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// Import the candidate and version types.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
/// Import the policy's validated options and the configuration spelling of a rule.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    MarkdownAutofixOptions,
    PolicyConfig,
    markdown_rule_name,
};
/// Import the compiled `exclude` patterns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_exclude::{
    ExcludeMatcher,
    compile_exclude,
};
/// Import what one usable linter run returns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::{
    LintRun,
    RemainingFinding,
};
/// Import the engine-failure codes.
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// Import the event form of a pathname.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
/// Import the lifecycle's candidates and the correction a fix applies.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
    LifecycleContent,
};
/// Import the finding and outcome types of a check.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyOutcome,
};
/// Import the lifecycle points;
///  a direct fix and a commit's patch-enabled pass correct.
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Import the conversion of Git's pathname bytes to a path.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// Import the facts interface for the repository's top level.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import the repository location answer.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// Import the worktree's top level from Git's answer.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Rc<T>` is a shared,
///  read-only handle.
use std::rc::Rc;

/// The policy-local code of a candidate the fixes rewrite.
pub const MARKDOWN_AUTOFIX_CODE: &str = "markdown-autofix";

/// The policy-local code of a finding the fixes left.
pub const MARKDOWN_VIOLATION_CODE: &str = "markdown-violation";

/// What the person can do about a candidate the linter could not check.
pub const UNCHECKED_REMEDY: &str = "The Markdown candidate was not checked and nothing was changed; fix the cause, or pass --no-enforce-markdown/autofix to skip this policy for one command.";

/// What:
///  One candidate for the linter.
///  `'a` names how long the borrowed parts last.
/// Why:
///   The linter runs from the top level,
///  so `.lfsconfig`,
///  `.gitattributes` and linked
///       images resolve as they do for the person,
///  and lints `source` as the file at `path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LintRequest = { topLevel: string; options: MarkdownAutofixOptions; path: Uint8Array; source: Uint8Array };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct LintRequest<'a> {
    /// The repository's top level,
    ///  the linter's working directory.
    pub top_level: &'a Path,
    /// The policy's rules and exclude patterns.
    pub options: &'a MarkdownAutofixOptions,
    /// The candidate's pathname,
    ///  relative to the top level,
    ///  as Git's raw bytes.
    pub path: &'a [u8],
    /// The candidate's bytes,
    ///  already known to be UTF-8.
    pub source: &'a [u8],
}

/// What:
///  Whatever lints one candidate.
///  A `trait` is a named set of methods,
///  like a TS
///       `interface`;
///  `&mut self` lends it for writing,
///  because it may remember state
///       across candidates.
/// Why:
///   The executable runs the linked linter on a guarded thread;
///  tests answer from a script,
///  so every branch
///       of the policy is reached without running the real linter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MarkdownLinter { lint(request: LintRequest): LintRun } // throws string
/// ```
pub trait MarkdownLinter {
    /// Lint one candidate:
    ///  the usable run,
    ///  or why there is none,
    ///  for the person.
    fn lint(
        &mut self,
        request: &LintRequest<'_>,
    ) -> Result<LintRun, String>;
}

/// What:
///  The policy's state for one invocation:
///  its options,
///  its linter and the compiled
///       exclude patterns.
///  `Box<dyn MarkdownLinter>` owns "any linter",
///  chosen at run time.
/// Why:
///   The lifecycle sets the options once;
///  the patterns compile on first use,
///  and a
///       failure to compile is remembered,
///  like the scanner's rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkdownState = { options: MarkdownAutofixOptions; linter: MarkdownLinter; exclude?: ExcludeMatcher | string };
/// ```
pub struct MarkdownState {
    /// The policy's validated options;
    ///  defaults until the configuration is loaded.
    pub options: MarkdownAutofixOptions,
    /// What lints a candidate.
    pub linter: Box<dyn MarkdownLinter>,
    /// The compiled exclude patterns,
    ///  or the reason they did not compile.
    exclude: Option<Result<ExcludeMatcher, String>>,
}

/// What:
///  A state over `linter` with the default options and nothing compiled.
/// Why:
///   Every lifecycle builds its checks the same way and then sets the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markdownState = (linter: MarkdownLinter): MarkdownState => ({ options: defaults.markdownAutofix, linter });
/// ```
pub fn markdown_state(linter: Box<dyn MarkdownLinter>) -> MarkdownState {
    return MarkdownState {
        options: PolicyConfig::defaults().markdown_autofix,
        linter,
        exclude: None,
    };
}

/// What:
///  `impl MarkdownState { ... }` attaches the one question about exclusion.
/// Why:
///   The patterns compile at most once per invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MarkdownState { excludes(path: Uint8Array): boolean }
/// ```
impl MarkdownState {
    /// What:
    ///  Whether the exclude patterns name `path`;
    ///  `Err` is the compile failure.
    /// Why:
    ///   An excluded candidate is left alone before its bytes are read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// excludes(path: Uint8Array): boolean; // throws string
    /// ```
    fn excludes(
        &mut self,
        path: &[u8],
    ) -> Result<bool, String> {
        if self.exclude.is_none() {
            self.exclude = Some(compile_exclude(self.options.exclude.as_slice()));
        }
        match &self.exclude {
            Some(Ok(matcher)) => return Ok(matcher.excludes(path)),
            Some(Err(reason)) => return Err(reason.clone()),
            None => {
                return Err(String::from(
                    "monochromatic-git-policy-cli did not compile the markdown/autofix exclude patterns; this is a defect in monochromatic-git-policy-cli.",
                ));
            }
        }
    }
}

/// What:
///  Whether a pathname ends in `.md` or `.mdx`,
///  with exactly that case,
///  by the
///       platform's rule for a file name's extension.
/// Why:
///   The linter decides the language with the same rule (`run_paths.rs`,
///       `language_of`) and refuses any other name read from standard input;
///  a name such
///       as `.md`,
///  with no extension under that rule,
///  is therefore not Markdown here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMarkdownPath = (path: string) => ['md', 'mdx'].includes(extname(path).slice(1));
/// ```
pub fn is_markdown_path(path: &[u8]) -> bool {
    let Some(spelled) = path_from_git_bytes(path) else {
        return false;
    };
    // `.and_then(OsStr::to_str)` keeps only an extension that is text.
    match spelled.extension().and_then(std::ffi::OsStr::to_str) {
        Some("md") | Some("mdx") => return true,
        _ => return false,
    }
}

/// What:
///  Whether the policy inspects a candidate at all.
/// Why:
///   Deletions have no content;
///  symbolic links and submodules are not files of text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEligible = (c) => c.change !== 'deleted' && (c.mode === 'regular' || c.mode === 'executable') && isMarkdownPath(c.path);
/// ```
fn is_eligible(candidate: &Candidate) -> bool {
    if candidate.change == CandidateChange::Deleted {
        return false;
    }
    if candidate.mode != CandidateMode::Regular && candidate.mode != CandidateMode::Executable {
        return false;
    }
    return is_markdown_path(candidate.path.as_slice());
}

/// What:
///  The outcome of a candidate the policy could not check,
///  naming that candidate.
/// Why:
///   The policy's own machinery failed,
///  which is `policy-incomplete`;
///  the event names
///       the file in its own field and the message says what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unchecked = (path, reason): PolicyOutcome => ({ kind: 'failed', code: 'policy-incomplete', message: `${reason}. ${REMEDY}`, path });
/// ```
fn unchecked(
    path: Option<&[u8]>,
    reason: &str,
) -> PolicyOutcome {
    return PolicyOutcome::Failed {
        code: EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
        message: format!("{reason}. {UNCHECKED_REMEDY}"),
        // `.map(EventPath::from_git_bytes)` renders the pathname when there is one.
        path: path.map(EventPath::from_git_bytes),
    };
}

/// What:
///  The repository's top level,
///  from Git's answer about where the command runs.
/// Why:
///   The linter runs there;
///  a missing answer is a repository fact that could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function topLevel(facts): Promise<string>;
/// ```
fn top_level<F: RepositoryFacts>(facts: &mut F) -> Result<PathBuf, PolicyOutcome> {
    let location: RepositoryLocation = match facts.location() {
        Ok(found) => found,
        Err(message) => {
            return Err(PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message,
                path: None,
            });
        }
    };
    match worktree_root(&location.identity) {
        Some(root) => return Ok(root.to_path_buf()),
        None => {
            return Err(PolicyOutcome::Failed {
                code: EngineFailureCode::ContentUnavailable,
                message: String::from(
                    "monochromatic-git-policy-cli could not find the repository's top level, where monochromatic-lint must run.",
                ),
                path: None,
            });
        }
    }
}

/// What:
///  The rules of the options as configured,
///  joined by `, `.
/// Why:
///   The autofix finding lists them,
///  as the installed wrapper's did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ruleList = (options) => options.rules.join(', ');
/// ```
fn rule_list(options: &MarkdownAutofixOptions) -> String {
    let mut names: Vec<String> = Vec::new();
    for rule in &options.rules {
        names.push(format!(
            "running_every_check_in_order/fixing_markdown_in_process/{}",
            markdown_rule_name(*rule)
        ));
    }
    return names.join(", ");
}

/// What:
///  The finding for one remaining linter finding,
///  in the installed wrapper's words:
///       `<rule> at <path>:<line>:<column>: <message>`.
/// Why:
///   The person sees which rule,
///  where,
///  and why,
///  without the linter's own output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const violation = (path, d) => ({ code: 'markdown-violation', message: `${d.ruleId} at ${path}:${d.line}:${d.column}: ${d.message}`, path });
/// ```
fn violation(
    path: &EventPath,
    remaining: &RemainingFinding,
) -> PolicyFinding {
    return PolicyFinding {
        code: MARKDOWN_VIOLATION_CODE,
        message: format!(
            "{} at {}:{}:{}: {}",
            markdown_rule_name(remaining.rule),
            path.text(),
            remaining.line,
            remaining.column,
            remaining.message
        ),
        path: Some(path.clone()),
        location: None,
        fix_available: false,
        commit_correction: None,
    };
}

/// What:
///  The findings of one candidate the linter ran on,
///  and the correction a fix applies.
/// Why:
///   An unchanged source reports only what is left;
///  a changed one reports the
///       rewrite first,
///  with a correction wherever the caller may apply one:
///  a direct fix,
///  or a commit's own patch-enabled pass
///  (`canApplyPatches`),
///  as `final-newline` already corrects there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateFindings(content, candidate, bytes, run, options, trigger, canApplyPatches): PolicyFinding[];
/// ```
fn candidate_findings(
    content: &mut ContentState,
    candidate: &Candidate,
    bytes: Rc<[u8]>,
    run: LintRun,
    options: &MarkdownAutofixOptions,
    trigger: Trigger,
    can_apply_patches: bool,
) -> Vec<PolicyFinding> {
    let path: EventPath = EventPath::from_git_bytes(candidate.path.as_slice());
    let mut findings: Vec<PolicyFinding> = Vec::new();
    if run.fixed.as_slice() != &*bytes {
        let corrects: bool = trigger == Trigger::DirectFix || can_apply_patches;
        findings.push(PolicyFinding {
            code: MARKDOWN_AUTOFIX_CODE,
            message: format!(
                "monochromatic-lint --fix ({}) rewrites {}.",
                rule_list(options),
                path.text()
            ),
            path: Some(path.clone()),
            location: None,
            fix_available: corrects,
            commit_correction: None,
        });
        if corrects {
            content.propose(Correction {
                path: candidate.path.clone(),
                mode: candidate.mode,
                before: bytes,
                after: Rc::from(run.fixed),
            });
        }
    }
    for remaining in &run.remaining {
        findings.push(violation(&path, remaining));
    }
    return findings;
}

/// What:
///  Check every candidate of the lifecycle.
///  `<F: RepositoryFacts>` accepts any facts
///       provider;
///  `&mut MarkdownState` lends the policy's linter and patterns.
/// Why:
///   See the module comment.
///  A policy with no rule selected has nothing to run;
///  the
///       first candidate the linter cannot check ends the policy with that candidate named.
///
///  `can_apply_patches` says whether the caller may take a correction,
///  which it may at a direct fix and in a commit's own patch-enabled pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkMarkdown(content, lifecycle, facts, state, trigger, canApplyPatches): Promise<PolicyOutcome>;
/// ```
pub fn check_markdown<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
    state: &mut MarkdownState,
    trigger: Trigger,
    can_apply_patches: bool,
) -> PolicyOutcome {
    let version: Rc<CandidateVersion> = match content.version(lifecycle, facts) {
        Ok(Some(found)) => found,
        Ok(None) => return PolicyOutcome::Findings(Vec::new()),
        Err(outcome) => return outcome,
    };
    let mut findings: Vec<PolicyFinding> = Vec::new();
    if state.options.rules.is_empty() {
        return PolicyOutcome::Findings(findings);
    }
    for candidate in version.candidates() {
        if !is_eligible(candidate) {
            continue;
        }
        match state.excludes(candidate.path.as_slice()) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(reason) => return unchecked(None, reason.as_str()),
        }
        let bytes: Rc<[u8]> = match content.bytes(candidate) {
            Ok(read) => read,
            Err(outcome) => return outcome,
        };
        // A candidate that is not UTF-8 is not text the linter can read; it is skipped.
        if std::str::from_utf8(&bytes).is_err() {
            continue;
        }
        // The facts provider remembers the location, so asking again starts no process.
        let top: PathBuf = match top_level(facts) {
            Ok(found) => found,
            Err(outcome) => return outcome,
        };
        let request: LintRequest<'_> = LintRequest {
            top_level: top.as_path(),
            options: &state.options,
            path: candidate.path.as_slice(),
            source: &bytes,
        };
        let run: LintRun = match state.linter.lint(&request) {
            Ok(usable) => usable,
            Err(reason) => return unchecked(Some(candidate.path.as_slice()), reason.as_str()),
        };
        findings.extend(candidate_findings(
            content,
            candidate,
            bytes,
            run,
            &state.options,
            trigger,
            can_apply_patches,
        ));
    }
    return PolicyOutcome::Findings(findings);
}

/// Eligibility,
///  exclusion,
///  finding and correction controls stay out of the release executable.
#[cfg(test)]
#[path = "policy_markdown_tests.rs"]
mod tests;

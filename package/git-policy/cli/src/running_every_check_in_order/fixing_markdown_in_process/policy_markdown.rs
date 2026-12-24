//! What:
//!  The optional `markdown/autofix` policy:
//!  every Markdown and Rust candidate the lifecycle offers is passed through
//!  `monochromatic-lint --fix` with the policy's rules;
//!  a changed source is reported,
//!  and corrected on `git monochromatic-git-policy-cli fix`,
//!  and each finding the fixes leave is reported as it is.
//! Why:
//!  The policy's rules are the wrapper's established ones:
//!  deleted files,
//!  symbolic links and submodules are skipped,
//!  and so are excluded paths before any linter starts and contents that are not UTF-8;
//!  with `semantic-line-breaks` a file the linter cannot check is noted and left as typed;
//!  candidates are linted in candidate order,
//!  several at once when the host allows it;
//!  the codes and words of both findings are kept.
//!  One thing differs by design:
//!  the extension test is the linter's own (`.md` and `.mdx`,
//!  exact case),
//!  so no file is sent that the linter refuses.
//!  The autofix finding keeps the wrapper's established words,
//!  which name the linter `monochromatic-lint`,
//!  so the message a reader or a test matches does not move with the wrapper's own name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = await rewriteCandidates({ rules, exclude, repositoryRoot, canApplyPatches, candidates });
//! ```

/// Import the candidate and version types.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateVersion,
};
/// Import the policy's validated options and rule identity.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    MarkdownAutofixOptions,
    MarkdownRule,
    PolicyConfig,
};
/// Import the compiled `exclude` patterns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_exclude::{
    ExcludeMatcher,
    compile_exclude,
};
/// Import what one usable linter run returns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::LintRun;
/// Import the per-candidate decisions and findings.
use crate::running_every_check_in_order::fixing_markdown_in_process::policy_markdown_candidates::{
    candidate_findings,
    is_eligible,
    top_level,
    unchecked,
    unchecked_note,
};
/// Import the lifecycle's candidates and the correction a fix applies.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// Import the finding,
/// note and outcome types of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyNote,
    PolicyOutcome,
};
/// Import the lifecycle points;
///  a direct fix and a commit's patch-enabled pass correct.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Import the facts interface for the repository's top level.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Rc<T>` is a shared,
///  read-only handle.
use std::rc::Rc;

/// The policy-local code of a candidate the fixes rewrite.
pub const MARKDOWN_AUTOFIX_CODE: &str = super::policy_markdown_candidates::MARKDOWN_AUTOFIX_CODE;

/// The policy-local code of a finding the fixes left.
pub const MARKDOWN_VIOLATION_CODE: &str =
    super::policy_markdown_candidates::MARKDOWN_VIOLATION_CODE;

/// What the person can do about a candidate the linter could not check.
pub const UNCHECKED_REMEDY: &str = super::policy_markdown_candidates::UNCHECKED_REMEDY;

/// What:
///  One candidate for the linter.
///  `'a` names how long the borrowed parts last.
/// Why:
///   The linter runs from the top level,
///  so `.lfsconfig`,
///  `.gitattributes` and linked images resolve as they do for the person,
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
///  like a TS `interface`;
///  `&mut self` lends it for writing,
///  because it may remember state across candidates.
/// Why:
///   The executable runs the linked linter on a guarded thread;
///  tests answer from a script,
///  so every branch of the policy is reached without running the real linter.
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

    /// Lint a batch of candidates and answer each in request order.
    /// Why:
    ///  The executable's linter overrides this to run several files at once;
    ///  a scripted test linter keeps the one-at-a-time default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lintMany(requests: LintRequest[]): Result<LintRun, string>[];
    /// ```
    fn lint_many(
        &mut self,
        requests: &[LintRequest<'_>],
    ) -> Vec<Result<LintRun, String>> {
        let mut answers: Vec<Result<LintRun, String>> = Vec::with_capacity(requests.len());
        for request in requests {
            answers.push(self.lint(request));
        }
        return answers;
    }
}

/// What:
///  The policy's state for one invocation:
///  its options,
///  its linter and the compiled exclude patterns.
///  `Box<dyn MarkdownLinter>` owns "any linter",
///  chosen at run time.
/// Why:
///   The lifecycle sets the options once;
///  the patterns compile on first use,
///  and a failure to compile is remembered,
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
///  by the platform's rule for a file name's extension.
/// Why:
///  The linter decides the language with the same rule (`run_paths.rs`,
///  `language_of`) and refuses any other name read from standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMarkdownPath = (path: string) => ['md', 'mdx'].includes(extname(path).slice(1));
/// ```
pub fn is_markdown_path(path: &[u8]) -> bool {
    return super::policy_markdown_candidates::is_markdown_path(path);
}

/// What:
///  Check every candidate of the lifecycle.
///  `<F: RepositoryFacts>` accepts any facts provider;
///  `&mut MarkdownState` lends the policy's linter and patterns.
/// Why:
///   See the module comment.
///  A policy with no rule selected has nothing to run;
///  the first candidate the linter cannot check ends the policy with that candidate named.
///
///  `can_apply_patches` says whether the caller may take a correction,
///  which it may at a direct fix and in a commit's own patch-enabled pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkMarkdown(content, lifecycle, facts, state, trigger, canApplyPatches): Promise<PolicyOutcome>;
/// ```
pub(crate) fn check_markdown<F: RepositoryFacts>(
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
    if !state
        .options
        .rules
        .contains(&MarkdownRule::SemanticLineBreaks)
    {
        for candidate in version.candidates() {
            if !is_eligible(candidate, state.options.rules.as_slice()) {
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
    let mut notes: Vec<PolicyNote> = Vec::new();
    let mut to_read: Vec<&Candidate> = Vec::new();
    for candidate in version.candidates() {
        if !is_eligible(candidate, state.options.rules.as_slice()) {
            continue;
        }
        match state.excludes(candidate.path.as_slice()) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(reason) => return unchecked(None, reason.as_str()),
        }
        to_read.push(candidate);
    }
    content.read_ahead(to_read.as_slice());
    let mut readable: Vec<(&Candidate, Rc<[u8]>)> = Vec::new();
    for candidate in to_read {
        let bytes: Rc<[u8]> = match content.bytes(candidate) {
            Ok(read) => read,
            Err(outcome) => return outcome,
        };
        if std::str::from_utf8(&bytes).is_err() {
            if trigger != Trigger::PostCommit {
                notes.push(unchecked_note(
                    candidate.path.as_slice(),
                    "the file is not valid UTF-8",
                ));
            }
            continue;
        }
        readable.push((candidate, bytes));
    }
    if readable.is_empty() {
        if notes.is_empty() {
            return PolicyOutcome::Findings(findings);
        }
        return PolicyOutcome::FindingsWithNotes {
            findings,
            notes,
        };
    }
    let top: PathBuf = match top_level(facts) {
        Ok(found) => found,
        Err(outcome) => return outcome,
    };
    let results: Vec<Result<LintRun, String>> = {
        let mut requests: Vec<LintRequest<'_>> = Vec::with_capacity(readable.len());
        for (candidate, bytes) in &readable {
            requests.push(LintRequest {
                top_level: top.as_path(),
                options: &state.options,
                path: candidate.path.as_slice(),
                source: bytes.as_ref(),
            });
        }
        state.linter.lint_many(requests.as_slice())
    };
    let mut results_iter = results.into_iter();
    for (candidate, bytes) in readable {
        let Some(result): Option<Result<LintRun, String>> = results_iter.next() else {
            break;
        };
        match result {
            Ok(run) => findings.extend(candidate_findings(
                content,
                candidate,
                bytes,
                run,
                &state.options,
                trigger,
                can_apply_patches,
            )),
            Err(reason) => {
                // The pre-forward pass of a commit already named a file the engine could not check; the
                // post-commit gate checks the same landed paths and repeats nothing.
                if trigger != Trigger::PostCommit {
                    notes.push(unchecked_note(candidate.path.as_slice(), reason.as_str()));
                }
            }
        }
    }
    if notes.is_empty() {
        return PolicyOutcome::Findings(findings);
    }
    return PolicyOutcome::FindingsWithNotes {
        findings,
        notes,
    };
}

/// Eligibility,
///  exclusion,
///  finding and correction controls stay out of the release executable.
#[cfg(test)]
#[path = "policy_markdown_tests.rs"]
mod tests;

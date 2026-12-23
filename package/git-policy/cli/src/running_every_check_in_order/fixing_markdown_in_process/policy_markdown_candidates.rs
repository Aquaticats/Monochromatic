//! What:
//!  The per-candidate decisions and findings of the `markdown/autofix` policy:
//!  eligibility,
//!  the top level,
//!  the finding words and the proposed correction,
//!  and the note for a file the linter cannot check.
//! Why:
//!  `policy_markdown.rs` owns the lifecycle loop and its state;
//!  these pure decisions sit apart so the policy stays under the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const eligible = rulesFor(candidate); const finding = candidateFindings(...); const note = uncheckedNote(path, reason);
//! ```

/// Import the candidate's mode and change kinds.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// Import the candidate type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::Candidate;
/// Import the policy's validated options and rule name.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    MarkdownAutofixOptions,
    MarkdownRule,
    markdown_rule_name,
};
/// Import what one usable linter run returns.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::{
    LintRun,
    RemainingFinding,
};
/// Import the engine-failure codes.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// Import the event form of a pathname and the lifecycle content state.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
};
/// Import the finding,
/// note and outcome types.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    PolicyFinding,
    PolicyNote,
    PolicyOutcome,
};
/// Import the lifecycle point that decides whether the post-commit gate repeats a note.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Import the conversion of Git's pathname bytes to a path.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// Import the repository facts the top level comes from.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;
/// `Rc<T>` is a shared,
///  read-only handle.
use std::rc::Rc;

/// The policy-local code of a candidate the fixes rewrite.
pub(crate) const MARKDOWN_AUTOFIX_CODE: &str = "markdown-autofix";

/// The policy-local code of a finding the fixes left.
pub(crate) const MARKDOWN_VIOLATION_CODE: &str = "markdown-violation";

/// What the person can do about a candidate the linter could not check.
pub(crate) const UNCHECKED_REMEDY: &str = "The Markdown candidate was not checked and nothing was changed; fix the cause, or pass --no-enforce-markdown/autofix to skip this policy for one command.";

/// The hint that follows a candidate left as it was typed when the linter could not check it.
const UNCHECKED_NOTE_HINT: &str = "Hint: the file was committed as it was typed; run monochromatic-lint by hand on it to see the error, fix the cause, or pass --no-enforce-markdown/autofix to skip this check for one command.";

/// What:
///  Whether a pathname ends in `.md` or `.mdx`,
///  with exactly that case,
///  by the platform's rule for a file name's extension.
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
pub(crate) fn is_markdown_path(path: &[u8]) -> bool {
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
///  Whether a pathname ends in `.rs`,
///  with exactly that case,
///  by the platform's rule for a file name's extension.
/// Why:
///  The line-break rule reads the doc comments of Rust files through the linter's Markdown projection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRustPath = (path: string) => extname(path).slice(1) === 'rs';
/// ```
fn is_rust_path(path: &[u8]) -> bool {
    let Some(spelled) = path_from_git_bytes(path) else {
        return false;
    };
    return spelled.extension().and_then(std::ffi::OsStr::to_str) == Some("rs");
}

/// What:
///  Whether the policy inspects a candidate at all.
/// Why:
///   Deletions have no content;
///  symbolic links and submodules are not files of text;
///  Rust files enter only when the line-break rule is selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEligible = (c, rules) => c.change !== 'deleted' && (c.mode === 'regular' || c.mode === 'executable') && (isMarkdownPath(c.path) || (rules.includes('semantic-line-breaks') && isRustPath(c.path)));
/// ```
pub(crate) fn is_eligible(
    candidate: &Candidate,
    rules: &[MarkdownRule],
) -> bool {
    if candidate.change == CandidateChange::Deleted {
        return false;
    }
    if candidate.mode != CandidateMode::Regular && candidate.mode != CandidateMode::Executable {
        return false;
    }
    if is_markdown_path(candidate.path.as_slice()) {
        return true;
    }
    return rules.contains(&MarkdownRule::SemanticLineBreaks)
        && is_rust_path(candidate.path.as_slice());
}

/// What:
///  The note for a candidate the linter could not check,
///  naming that candidate.
/// Why:
///   With `semantic-line-breaks` the commit never fails over a file the engine cannot handle:
///  the file is committed as it was typed and one line names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uncheckedNote = (path, reason) => ({ message: `could not check this file (${reason})`, path });
/// ```
pub(crate) fn unchecked_note(
    path: &[u8],
    reason: &str,
) -> PolicyNote {
    return PolicyNote {
        message: format!(
            "markdown/autofix could not check this file with monochromatic-lint ({reason}); it was committed as it was typed."
        ),
        path: Some(EventPath::from_git_bytes(path)),
        hint: Some(UNCHECKED_NOTE_HINT),
    };
}

/// What:
///  The outcome of a candidate the policy could not check,
///  naming that candidate.
/// Why:
///   The policy's own machinery failed,
///  which is `policy-incomplete`;
///  the event names the file in its own field and the message says what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unchecked = (path, reason): PolicyOutcome => ({ kind: 'failed', code: 'policy-incomplete', message: `${reason}. ${REMEDY}`, path });
/// ```
pub(crate) fn unchecked(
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
pub(crate) fn top_level<F: RepositoryFacts>(facts: &mut F) -> Result<PathBuf, PolicyOutcome> {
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
        names.push(format!("markdown/{}", markdown_rule_name(*rule)));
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
///  a changed one reports the rewrite first,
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
pub(crate) fn candidate_findings(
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

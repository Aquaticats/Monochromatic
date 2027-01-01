//! What:
//! The failure a person reads when `cargo binstall` finds no usable release archive for a crate this repository
//! publishes,
//! with compiling switched off.
//! Why:
//! cargo-binstall prints its reasons as `WARN resolve:` and `ERROR resolve:` lines and then stops with
//! `Fallback to cargo-install is disabled`;
//! alone,
//! that last line names no cause and no way forward.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // binstall-no-archive.ts
//! export function noArchiveFailure(scope: 'repo' | 'global', toolId: string, crate: string, version: string, outcome: RunOutcome): Error | undefined
//! ```

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `RunOutcome` from `super::runner`.
use super::runner::RunOutcome;
/// Imports `ScopeKind` from `super::scope`,
/// the scope of the run whose install found no archive.
use super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::the_command_a_remedy_prints::the_command;

/// The text cargo-binstall stops with when every way to fetch a prebuilt archive failed and compiling is off.
pub const COMPILE_DISABLED_TEXT: &str = "Fallback to cargo-install is disabled";

/// The markers of the lines in which cargo-binstall explains why one fetcher did not yield an archive.
const REASON_MARKERS: [&str; 2] = ["WARN resolve:", "ERROR resolve:"];

/// The characters cargo-binstall's error report draws around wrapped text.
const REPORT_DRAWING: [&str; 3] = ["\u{2502}", "\u{d7}", "\u{2570}\u{2500}\u{25b6}"];

/// Whether a word of cargo-binstall's report is text and not a drawing character of the error frame.
fn is_not_report_drawing(word: &&str) -> bool {
    return !REPORT_DRAWING.contains(word);
}

/// Whether a line holds one of the markers that introduce a reason.
fn has_reason_marker(line: &str) -> bool {
    for marker in REASON_MARKERS {
        if line.contains(marker) {
            return true;
        }
    }
    return false;
}

/// Whether the line is already among the reasons collected.
fn is_listed(
    reasons: &[String],
    line: &str,
) -> bool {
    for seen in reasons {
        if seen == line {
            return true;
        }
    }
    return false;
}

/// Whether cargo-binstall's output says it stopped because compiling is disabled,
/// however its error report wrapped the sentence.
pub fn stopped_for_disabled_compile(text: &str) -> bool {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(is_not_report_drawing)
        .collect();
    return words.join(" ").contains(COMPILE_DISABLED_TEXT);
}

/// The distinct reason lines of cargo-binstall's output,
/// in the order it printed them.
pub fn reason_lines(text: &str) -> Vec<String> {
    let mut reasons: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if has_reason_marker(trimmed) && !is_listed(&reasons, trimmed) {
            reasons.push(trimmed.to_string());
        }
    }
    return reasons;
}

/// What:
/// The failure for a repository crate whose `cargo binstall` stopped because no archive fit and compiling is off:
/// the tool,
/// the crate,
/// the version,
/// cargo-binstall's own reason lines,
/// and every way forward,
/// one part per line.
/// `None` when the output says anything else (a network failure,
/// a missing crate),
/// which keeps the generic failure text.
/// Why:
/// A repository crate is installed only from its release archive,
/// so the person needs to know the archive is the thing to fix,
/// and the reasons show whether it is missing,
/// lacks a program,
/// or could not be checked in time.
/// Each part is a line of its own rather than one text with breaks in it,
/// because that is how the terminal shows them and the writer's escape of a line's characters must not have to carry one
/// (issue 6882).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noArchiveFailure(scope: 'repo' | 'global', toolId: string, crate: string, version: string, outcome: RunOutcome): Error | undefined
/// ```
pub fn no_archive_failure(
    scope: ScopeKind,
    tool_id: &str,
    crate_name: &str,
    version: &str,
    outcome: &RunOutcome,
) -> Option<ToolchainError> {
    let text: String = format!("{}\n{}", outcome.stdout, outcome.stderr);
    if !stopped_for_disabled_compile(&text) {
        return None;
    }
    let reasons: Vec<String> = reason_lines(&text);
    // What:     the parts of the failure, in the order a person reads them: what was wanted, the rule, the reasons,
    //           the line cargo-binstall stopped with, and the ways forward.
    // Why:      each part is a line of its own, so a reason line of cargo-binstall's own output and this crate's
    //           sentences read the same way a person sees them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [opening, rule];
    // ```
    let mut lines: Vec<String> = vec![
        format!(
            "cargo binstall found no prebuilt release archive it could use for {tool_id} (crate {crate_name}, version {version}) on this platform."
        ),
        "This repository publishes the crate, so it is installed only from its release archive and is never compiled from source."
            .to_string(),
    ];
    if reasons.is_empty() {
        lines.push("cargo-binstall printed no reason line.".to_string());
    } else {
        lines.push("cargo-binstall gave these reasons:".to_string());
        for reason in &reasons {
            lines.push(format!("  {reason}"));
        }
    }
    lines.push(format!("It then stopped with: {COMPILE_DISABLED_TEXT}."));
    lines.push("Ways to proceed:".to_string());
    lines.push(format!(
        "- Publish a release of the crate whose archive for this platform holds every program the crate declares, \
         then run `{}` and install again.",
        the_command(scope, "update", tool_id)
    ));
    lines.push(format!(
        "- Lock a version whose release archive fits: name that version in the plan's request for {tool_id}, \
         run `{}`, and install again.",
        the_command(scope, "update", tool_id)
    ));
    lines.push(
        "- If a reason above is a timeout or a rate limit, give the install a GitHub token (set GITHUB_TOKEN, or sign in with \
         `gh auth login`) and install again; raising BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT also makes it wait longer for the answer."
            .to_string(),
    );
    return Some(ToolchainError::failure_lines(lines));
}

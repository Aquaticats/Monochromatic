//! What:
//!  The sentences a guarded linter run leaves behind:
//!  the reason a later candidate is refused after one was abandoned,
//!  and the person's explanation of each guard failure.
//! Why:
//!  Both the guarded run and its controls read the same words,
//!  and keeping them apart from the engine keeps each file under the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reason = guardFailureReason(failure); const abandoned = ABANDONED_REASON;
//! ```

/// Import the guard's failure kinds and the output explanation bound.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_guard::GuardFailure;
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::explanation;

/// The reason every candidate after an abandoned one gets.
/// Why:
///  An abandoned thread cannot be stopped and may still be working or holding memory;
///  starting another beside it for each later candidate could pile them up,
///  so the rest of the command leaves its Markdown candidates unchecked and says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABANDONED_REASON = 'an earlier Markdown check did not finish ...';
/// ```
pub(crate) const ABANDONED_REASON: &str = "an earlier Markdown check in this command did not finish and monochromatic-git-policy-cli stopped waiting \
     for it, so monochromatic-lint is not run again in this command; run the command again, or set the policy \
     markdown/autofix to off to skip the check";

/// What:
///  The sentence for a guarded run that produced no result.
/// Why:
///   Each cause tells the person what happened and the way forward in the linter's terms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guardFailureReason(failure: GuardFailure): string;
/// ```
pub(crate) fn guard_failure_reason(failure: &GuardFailure) -> String {
    match failure {
        GuardFailure::Start(reason) => {
            return format!(
                "monochromatic-git-policy-cli did not run the markdown check: {reason}"
            );
        }
        GuardFailure::Panicked(reason) => {
            return format!(
                "monochromatic-lint stopped with an internal error ({}); the file was not checked, run the \
                 command again, run monochromatic-lint by hand on the file to see the error, or set the policy \
                 markdown/autofix to off to skip the check",
                explanation(reason.as_str())
            );
        }
        GuardFailure::Quiet(window) => {
            return format!(
                "monochromatic-lint showed no sign of work for {} milliseconds and monochromatic-git-policy-cli stopped waiting for it \
                 (its thread stays in this process until the command ends); run the command again, run \
                 monochromatic-lint by hand on the file to see why it stalls, or set the policy markdown/autofix \
                 to off to skip the check",
                window.as_millis()
            );
        }
        GuardFailure::Ceiling(ceiling) => {
            return format!(
                "monochromatic-lint ran for {} seconds, the longest monochromatic-git-policy-cli lets one Markdown check run, and monochromatic-git-policy-cli stopped waiting \
                 for it (its thread stays in this process until the command ends); run the command again, run \
                 monochromatic-lint by hand on the file, or set the policy markdown/autofix to off to skip the check",
                ceiling.as_secs()
            );
        }
        GuardFailure::Vanished => {
            return String::from(
                "the thread that runs monochromatic-lint ended without a result; this is a defect in monochromatic-git-policy-cli.",
            );
        }
    }
}

//! What:
//!     Answers the text a failed host command said,
//!     JavaScript-trimmed,
//!     or `no output` when both streams are blank.
//! Why:
//!     Every failed `utmctl` call and Mac script quotes the host's words this same way,
//!     and each file that needs this answer reads it without the UTM folder's hub.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utmctl.ts: failureDetail
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences quote a command's streams with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = answer.stderr.trim() || answer.stdout.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the host call answer whose streams a failure sentence quotes.
/// What:
///     `HostCommandAnswer` holds a remote call's exit status and both streams.
///     Its sibling is today's `HostCommandAnswer`.
/// Why:
///     Every failed Mac call names its own words from these streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostCommandAnswer = { status: number; stdout: string; stderr: string };
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::HostCommandAnswer;

/// Answer the text a failed command said,
/// JavaScript-trimmed,
/// or `no output` when both streams are blank.
/// What:
///     `pub(crate) fn failure_detail(answer: &HostCommandAnswer) -> String` prefers trimmed standard error and then trimmed standard output.
///     Its sibling is today's inline `(answer.stderr.trim() || answer.stdout.trim() || 'no output')` template.
/// Why:
///     Every failed `utmctl` call and Mac script quotes the host's words this same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureDetail = (answer) => answer.stderr.trim() || answer.stdout.trim() || 'no output';
/// ```
pub(crate) fn failure_detail(answer: &HostCommandAnswer) -> String {
    let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
    if !stderr_trimmed.is_empty() {
        return stderr_trimmed;
    }
    let stdout_trimmed: String = trim_javascript(answer.stdout.as_str()).to_owned();
    if !stdout_trimmed.is_empty() {
        return stdout_trimmed;
    }
    return String::from("no output");
}

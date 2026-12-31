//! What:
//!  Human-readable lines for starting one unit and for waiting on started units.
//! Why:
//!  The launcher prints one line per unit and a `systemctl --user is-active` hint,
//!  and the captured corpus pins both texts byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { formatStartLine, formatWaitHint } from './report.ts';
//! ```

/// Import the JavaScript-compatible trim used on captured stderr.
use monochromatic_javascript_text::trim_javascript as javascript_trim;

/// What:
///  Describe how starting one transient unit ended.
///  `status` uses `i32`,
///  the signed width of process exit codes and signals,
///  and `stderr` is borrowed because the line is built in one pass.
/// Why:
///  The launcher prints `<unit>: started` or the trimmed systemd-run error,
///  falling back to the status when the program wrote nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${unit}: ${status === 0 ? 'started' : stderr.trim() || `systemd-run ended with status ${status}`}`
/// ```
pub fn format_start_line(
    unit: &str,
    status: i32,
    stderr: &str,
) -> String {
    // What: A zero exit status means systemd-run accepted the unit.
    // Why: Successful starts print only the word started.
    if status == 0 {
        return format!("{unit}: started");
    }
    // What: Trim the program's standard error the way JavaScript did.
    // Why: The captured line has no trailing newline or surrounding blanks.
    let trimmed: &str = javascript_trim(stderr);
    // What: Check whether any diagnostic text remains.
    // Why: An empty error text falls back to the exact status sentence.
    if trimmed.is_empty() {
        return format!("{unit}: systemd-run ended with status {status}");
    }
    // What: Format the unit and its trimmed error text.
    // Why: This is the failed unit line the launcher prints.
    return format!("{unit}: {trimmed}");
}

/// What:
///  Build the `systemctl --user is-active` command line for waiting on units.
/// Why:
///  The launcher prints this hint only when at least one unit started,
///  listing also-waited units before file units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `wait with: systemctl --user is-active ${units.join(' ')}`
/// ```
pub fn format_wait_hint(units: &[String]) -> String {
    // What: Join the unit names with single spaces.
    // Why: systemctl takes each unit name as its own argument.
    let joined: String = units.join(" ");
    // What: Prefix the fixed wait command with the joined names.
    // Why: This is the exact hint line captured from TypeScript.
    return format!("wait with: systemctl --user is-active {joined}");
}

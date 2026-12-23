//! What:
//!  The reader for controls a gate log names as not run.
//! Why:
//!  A green verdict must state which controls checked nothing and count none of them as passed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // notRunControlOf, notRunControlLinesFromLinesOf and notRunControlLinesOf in './native-rented-gate-summary.ts'
//! ```

/// What:
///  `trim_javascript_whitespace` and `timed_lines_of` normalize lines and parse stamped logs.
/// Why:
///  marker and control text are trimmed by JavaScript rules and canonical lines are timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { trim_javascript_whitespace } from './rented_options_javascript_text.rs'; import { timed_lines_of } from './rented_options_log_lines.rs';
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// What:
///  `timed_lines_of` splits a log into its lines and attaches the time each line carries.
///  Its sibling splitting on newlines would keep the timestamp as part of the control text.
/// Why:
///  a not-run control is read only from a line the gate log stamped,
///  so a step's echoed text cannot pass for a control's own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = timedLinesOf(log);
/// ```
use crate::rented_options_log_lines::timed_lines_of;

/// What:
///  `CONTROL_NOT_RUN_MARK` is the text every control line not run contains.
/// Why:
///  The summary names such controls and counts none as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONTROL_NOT_RUN_MARK = 'CONTROL NOT RUN';
/// ```
pub const CONTROL_NOT_RUN_MARK: &str = "CONTROL NOT RUN";
/// What:
///  `PID_NAMESPACE_NOT_RUN_MARK` identifies the four controls that ran on the machine itself.
/// Why:
///  Their not-run lines are excluded from the not-run list because another step counts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PID_NAMESPACE_NOT_RUN_MARK = 'PID NAMESPACE CONTROL NOT RUN';
/// ```
const PID_NAMESPACE_NOT_RUN_MARK: &str = "PID NAMESPACE CONTROL NOT RUN";

/// What:
///  `NotRunControl` names the marker kind and control name of one control not run.
/// Why:
///  The summary deduplicates by both fields and prints them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotRunControl = { readonly marker: string; readonly control: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
struct NotRunControl {
    /// What:
    ///  `marker: String` is the words before `CONTROL NOT RUN`,
    ///  or `UNNAMED`.
    /// Why:
    ///  The marker names the kind of control,
    ///  such as BTRFS or ZFS.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly marker: string;
    /// ```
    marker: String,
    /// What:
    ///  `control: String` is the control's own name or empty text when the line names none.
    /// Why:
    ///  The summary line and deduplication key both include it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly control: string;
    /// ```
    control: String,
}

/// What:
///  `not_run_control_of` reads one log line into a marker and control name when it names a control not run.
/// Why:
///  Lines naming no such control and the PID-namespace not-run lines are left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notRunControlOf({ text }) { /* find marker, skip PID namespace line, split marker and control */ }
/// ```
fn not_run_control_of(text: &str) -> Option<NotRunControl> {
    let at: usize = text.find(CONTROL_NOT_RUN_MARK)?;
    if text.contains(PID_NAMESPACE_NOT_RUN_MARK) {
        return None;
    }
    let marker_text: &str = trim_javascript_whitespace(&text[..at]);
    let after_raw: &str = trim_javascript_whitespace(&text[at + CONTROL_NOT_RUN_MARK.len()..]);
    let after: &str = match after_raw.strip_prefix(':') {
        Some(rest) => trim_javascript_whitespace(rest),
        None => after_raw,
    };
    let parenthesis_at: Option<usize> = after.find(" (");
    let control_text: &str = match parenthesis_at {
        Some(position) => trim_javascript_whitespace(&after[..position]),
        None => trim_javascript_whitespace(after),
    };
    let marker: &str = if marker_text.is_empty() {
        "UNNAMED"
    } else {
        marker_text
    };
    return Some(NotRunControl {
        marker: marker.to_string(),
        control: control_text.to_string(),
    });
}

/// What:
///  `not_run_control_lines_from_lines_of` prints one line per distinct control not run and a count sentence.
/// Why:
///  A green verdict must state which controls checked nothing and that none counts as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function notRunControlLinesFromLinesOf({ lines }) { /* deduplicate, format lines, append count */ }
/// ```
pub fn not_run_control_lines_from_lines_of(lines: &[String]) -> Vec<String> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut controls: Vec<NotRunControl> = Vec::new();
    for text in lines {
        let Some(found) = not_run_control_of(text) else {
            continue;
        };
        let key: String = format!("{}\u{0000}{}", found.marker, found.control);
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        controls.push(found);
    }
    if controls.is_empty() {
        return Vec::new();
    }
    let mut output: Vec<String> = Vec::new();
    for control in &controls {
        let line: String = if control.control.is_empty() {
            format!("not run: {} {CONTROL_NOT_RUN_MARK}", control.marker)
        } else {
            format!(
                "not run: {} {CONTROL_NOT_RUN_MARK}: {}",
                control.marker, control.control
            )
        };
        output.push(line);
    }
    let count: usize = controls.len();
    output.push(format!(
        "not run: {count} controls this run's log names as not run, none of them counted as passed"
    ));
    return output;
}

/// What:
///  `not_run_control_lines_of` reads only stamped gate log lines and prints their not-run controls.
/// Why:
///  The gate log carries timestamps,
///  and unstamped lines are dropped by the log reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function notRunControlLinesOf({ gateText }) {
///   return notRunControlLinesFromLinesOf({ lines: timedLinesOf({ text: gateText }).map((line) => line.text) });
/// }
/// ```
pub fn not_run_control_lines_of(gate_text: &str) -> Vec<String> {
    let decoded = timed_lines_of(gate_text);
    let texts: Vec<String> = decoded
        .iter()
        .map(|line| return line.text.clone())
        .collect();
    return not_run_control_lines_from_lines_of(&texts);
}

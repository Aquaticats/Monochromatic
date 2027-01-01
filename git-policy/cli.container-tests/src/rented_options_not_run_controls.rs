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
///  `NOT_RUN_MARKER` and `needs_another_filesystem` are the btrfs skip marker and its one acknowledged reason.
/// Why:
///  the gate verdict reads the same marker and reason the host release gate reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_RUN_MARKER, needs_another_filesystem } from './native-release-host-control-requirements.ts';
/// ```
use crate::smoke_execution_host_control_requirements::{
    NOT_RUN_MARKER,
    needs_another_filesystem,
};
/// What:
///  `trim_javascript_whitespace` and `timed_lines_of` normalize lines and parse stamped logs.
/// Why:
///  marker and control text are trimmed by JavaScript rules and canonical lines are timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { trim_javascript_whitespace } from './rented_options_javascript_text.rs'; import { timed_lines_of } from './rented_options_log_lines.rs';
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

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
    // `texts` collects each stamped line's text for the shared reader.
    let mut texts: Vec<String> = Vec::new();
    for line in timed_lines_of(gate_text) {
        texts.push(line.text);
    }
    return not_run_control_lines_from_lines_of(&texts);
}

/// What:
///  `BtrfsNotRunControls` holds the distinct btrfs controls a gate log names as not run
///  and how many of those skips were not acknowledged by the another-filesystem reason.
/// Why:
///  the gate verdict names the count and refuses a gate whose btrfs controls did not run unacknowledged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BtrfsNotRunControls = { readonly namedControls: number; readonly unacknowledgedControls: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BtrfsNotRunControls {
    /// What:
    ///  `named_controls: usize` counts the distinct btrfs controls whose skip lines the gate log holds.
    /// Why:
    ///  `usize` is the natural count sibling of the collection lengths;
    ///  `u32` and `u64` would need casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly namedControls: number;
    /// ```
    pub named_controls: usize,
    /// What:
    ///  `unacknowledged_controls: usize` counts those distinct controls whose skip line lacks the another-filesystem reason.
    /// Why:
    ///  any such unacknowledged skip turns the gate verdict red.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly unacknowledgedControls: number;
    /// ```
    pub unacknowledged_controls: usize,
}

/// What:
///  `btrfs_not_run_controls_of` counts the distinct btrfs controls a stamped gate log names as not run
///  and which of them were not acknowledged by the another-filesystem reason.
/// Why:
///  the gate verdict names the count of controls that did not run and refuses the ones not acknowledged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function btrfsNotRunControlsOf(gateText) {
///   const seen = new Set();
///   let named = 0;
///   let unacknowledged = 0;
///   for (const line of timedLinesOf({ text: gateText })) {
///     if (!line.text.includes(NOT_RUN_MARKER)) continue;
///     const trimmed = line.text.trim();
///     if (trimmed.startsWith('not run: ')) continue;
///     const found = notRunControlOf(trimmed);
///     if (!found) continue;
///     const key = `${found.marker}\0${found.control}`;
///     if (seen.has(key)) continue;
///     seen.add(key);
///     named += 1;
///     if (!needsAnotherFilesystem(trimmed)) unacknowledged += 1;
///   }
///   return { namedControls: named, unacknowledgedControls: unacknowledged };
/// }
/// ```
pub fn btrfs_not_run_controls_of(gate_text: &str) -> BtrfsNotRunControls {
    // `HashSet::new` records the marker and control of each counted skip once.
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    // `named_controls` counts every distinct btrfs control named as not run.
    let mut named_controls: usize = 0;
    // `unacknowledged_controls` counts those skips without the another-filesystem reason.
    let mut unacknowledged_controls: usize = 0;
    for timed in timed_lines_of(gate_text) {
        if !timed.text.contains(NOT_RUN_MARKER) {
            continue;
        }
        // `trim` removes nextest's indentation around the control's line.
        let trimmed: &str = timed.text.trim();
        if trimmed.starts_with("not run: ") {
            continue;
        }
        let Some(found) = not_run_control_of(trimmed) else {
            continue;
        };
        // `format!` builds the same marker-and-control key the summary deduplicates by.
        let key: String = format!("{}\u{0000}{}", found.marker, found.control);
        if !seen.insert(key) {
            continue;
        }
        named_controls += 1;
        if !needs_another_filesystem(trimmed) {
            unacknowledged_controls += 1;
        }
    }
    // `BtrfsNotRunControls` carries both counts to the verdict.
    return BtrfsNotRunControls {
        named_controls,
        unacknowledged_controls,
    };
}

/// What:
///  `btrfs_not_run_verdict_lines_of` returns the verdict line for the btrfs controls a gate log names as not run.
/// Why:
///  the verdict must name how many controls did not run and say a gate is not green when any skip lacks acknowledgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function btrfsNotRunVerdictLinesOf(gateText) {
///   const counts = btrfsNotRunControlsOf(gateText);
///   if (counts.namedControls === 0) return [];
///   if (counts.unacknowledgedControls === 0) {
///     return [`btrfs controls: ${counts.namedControls} did not run, and every one was acknowledged as needing another filesystem`];
///   }
///   return [`btrfs controls: ${counts.namedControls} did not run, and ${counts.unacknowledgedControls} of them were not acknowledged, so this gate is not green`];
/// }
/// ```
pub fn btrfs_not_run_verdict_lines_of(gate_text: &str) -> Vec<String> {
    // `counts` holds the distinct btrfs controls named and how many were unacknowledged.
    let counts: BtrfsNotRunControls = btrfs_not_run_controls_of(gate_text);
    if counts.named_controls == 0 {
        // `Vec::new` keeps the report unchanged when the log names no btrfs skip.
        return Vec::new();
    }
    if counts.unacknowledged_controls == 0 {
        // `vec!` returns the acknowledged-skip verdict line.
        return vec![format!(
            "btrfs controls: {} did not run, and every one was acknowledged as needing another filesystem",
            counts.named_controls
        )];
    }
    // `vec!` returns the not-green line naming both counts.
    return vec![format!(
        "btrfs controls: {} did not run, and {} of them were not acknowledged, so this gate is not green",
        counts.named_controls, counts.unacknowledged_controls
    )];
}

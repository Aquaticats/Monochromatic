//! What:
//!  Questions a guest driver asks about a pulled arm log:
//!  whether a line begins with a word,
//!  which markers a log lacks and what refusal an empty or incomplete log earns.
//! Why:
//!  A green exit status alone does not prove an arm ran;
//!  a pulled log is the guest's own unbounded output,
//!  so the scans are linear and the refusals name the first missing claim.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-arm-log.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { holdsLineStartingWith, missingMarkers, requireMarkers, requireAPulledLogHoldsText } from './mvm-guest-arm-log.ts';
//! ```

/// Import the guest driver refusal type:
/// an empty or incomplete pulled log refuses with the quoted last lines.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;

/// The markers a log lacks,
/// in the order the driver asked for them.
///
/// A marker counts when it appears anywhere in the text,
/// as the drivers have always read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingMarkers({ text, markers }): readonly string[] {
///   return markers.filter((marker) => !text.includes(marker));
/// }
/// ```
pub fn missing_markers(
    text: &str,
    markers: &[String],
) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for marker in markers {
        if !text.contains(marker.as_str()) {
            missing.push(marker.clone());
        }
    }
    return missing;
}

/// Refuse a pulled log that lacks any of the lines an arm performs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireMarkers({ text, markers, subject, because }): void {
///   const [missing] = missingMarkers({ text, markers });
///   if (missing !== undefined) throw new GuestDriverError(`${subject} lacks ${missing}; ${because}`);
/// }
/// ```
pub fn require_markers(
    text: &str,
    markers: &[String],
    subject: &str,
    because: &str,
) -> Result<(), GuestScriptRefusal> {
    let missing: Vec<String> = missing_markers(text, markers);
    if let Some(first) = missing.first() {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "{subject} lacks {first}; {because}"
        )));
    }
    return Ok(());
}

/// Refuse a pulled log that holds no text at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireAPulledLogHoldsText({ text, subject, because }): void {
///   if (text.length > 0) return;
///   throw new GuestDriverError(`${subject} holds no text at all; ${because}`);
/// }
/// ```
pub fn require_a_pulled_log_holds_text(
    text: &str,
    subject: &str,
    because: &str,
) -> Result<(), GuestScriptRefusal> {
    if !text.is_empty() {
        return Ok(());
    }
    return Err(GuestScriptRefusal::guest_driver(format!(
        "{subject} holds no text at all; {because}"
    )));
}

/// Whether one line begins with the given word.
///
/// The text is split on newlines alone;
/// a carriage return stays at the end of its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsLineStartingWith({ text, word }): boolean {
///   for (const line of text.split('\n')) if (line.startsWith(word)) return true;
///   return false;
/// }
/// ```
pub fn holds_line_starting_with(
    text: &str,
    word: &str,
) -> bool {
    for line in text.split('\n') {
        if line.starts_with(word) {
            return true;
        }
    }
    return false;
}

/// Sidecar tests for the guest arm log helpers.
#[cfg(test)]
#[path = "guest_script_arm_log_tests.rs"]
mod tests;

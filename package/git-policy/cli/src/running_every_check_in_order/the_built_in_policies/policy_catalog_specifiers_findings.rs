//! What:
//!  The findings chromapm's `catalog-specifiers` answer carries,
//!  read from its JSON lines as the engine's own findings.
//! Why:
//!  The rule and its wording belong to chromapm,
//!  so this policy reads only the finding kinds chromapm promises,
//!  their messages and their exact path bytes,
//!  and refuses an answer whose shape this release does not know.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const findings = findingsFromAnswer(stdout);
//! ```

/// Import the event form of a pathname.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::repository_path_in_an_event::EventPath;
/// Import the finding type of a check.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyFinding;

/// Every finding kind chromapm's answer can carry.
const FINDING_CODES: &[&str] = &[
    "unsupported-manifest-format",
    "invalid-manifest",
    "malformed-section",
    "duplicate-key",
    "non-string-specifier",
    "disallowed-specifier",
    "missing-catalog-entry",
];

/// The static code of one answer's kind word.
fn code_of(kind: &str) -> Option<&'static str> {
    for code in FINDING_CODES {
        if *code == kind {
            return Some(code);
        }
    }
    return None;
}

/// What:
///  Turn chromapm's JSON lines into the engine's findings.
/// Why:
///  A line that lacks a field the answer promises means the command answered another shape,
///  so the rule is not checked rather than read as clean or as a finding with invented text.
pub(super) fn findings_from_answer(stdout: &[u8]) -> Result<Vec<PolicyFinding>, String> {
    let text: String = match String::from_utf8(stdout.to_vec()) {
        Ok(decoded) => decoded,
        Err(error) => return Err(format!("the answer is not UTF-8 text: {error}")),
    };
    let mut findings: Vec<PolicyFinding> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let value: serde_json::Value = match serde_json::from_str(line) {
            Ok(parsed) => parsed,
            Err(error) => return Err(format!("the answer holds a line that is not JSON: {error}")),
        };
        let kind: &str = match value.get("kind").and_then(serde_json::Value::as_str) {
            Some(found) => found,
            None => return Err(String::from("the answer holds a finding without a kind")),
        };
        let code: &'static str = match code_of(kind) {
            Some(found) => found,
            None => {
                return Err(format!(
                    "the answer holds a finding kind this release does not know: {kind}"
                ));
            }
        };
        let message: String = match value.get("message").and_then(serde_json::Value::as_str) {
            Some(found) => found.to_owned(),
            None => {
                return Err(String::from(
                    "the answer holds a finding without its message",
                ));
            }
        };
        let raw_path: &Vec<serde_json::Value> =
            match value.get("pathBytes").and_then(serde_json::Value::as_array) {
                Some(found) => found,
                None => {
                    return Err(String::from(
                        "the answer holds a finding without its path bytes",
                    ));
                }
            };
        let mut path: Vec<u8> = Vec::with_capacity(raw_path.len());
        for number in raw_path {
            let wide: u64 = match number.as_u64() {
                Some(found) => found,
                None => {
                    return Err(String::from(
                        "the answer holds a path byte that is not a number",
                    ));
                }
            };
            let byte: u8 = match u8::try_from(wide) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the answer holds a path byte out of range: {error}"
                    ));
                }
            };
            path.push(byte);
        }
        findings.push(PolicyFinding {
            code,
            message,
            path: Some(EventPath::from_git_bytes(path.as_slice())),
            location: None,
            fix_available: false,
            commit_correction: None,
        });
    }
    return Ok(findings);
}

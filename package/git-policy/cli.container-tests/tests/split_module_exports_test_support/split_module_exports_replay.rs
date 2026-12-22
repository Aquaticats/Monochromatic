//! What:
//!  Replaying every captured call against the ported inline module and
//!  re-export path functions,
//!  and checking the captured round 6 readings against the counted results.
//! Why:
//!  The committed capture is the durable oracle for every named test,
//!  including its negative paths and its integration trees.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(moduleShapeOf(input)).toEqual(output);
//! ```

/// Import the blanking adapter.
use crate::blanking::blank_non_code_preserving_lines;
/// Import the captured call records.
use crate::support::{
    CapturedCall,
    RoundReading,
    named_case,
};
/// Import the inline module shape reader.
use git_policy_cli_container_tests::split_module_exports_inline_modules_in_a_text::module_shape_of;
/// Import the re-export path types and reader.
use git_policy_cli_container_tests::split_module_exports_whether_a_path_stays_inside_a_body::{
    ReExportPath,
    re_exports_a_name_of_an_inline_module,
};

// The sentence every round reading ends with.
const UNREAD_RE_EXPORTS: &str = "it reads a pub use in a lib.rs, the crate's root or a lifted package's, and not one inside a mod.rs";
// The reason round 6 gives when no re-export line stands.
const NO_RE_EXPORTS_SAID: &str = "no re-export stands outside a mod.rs";

// The round 6 reason sentence for one counted place with no lifted packages.
fn round_six_reason(
    counted: usize,
    holding: usize,
) -> String {
    if counted == 0 {
        return format!("{NO_RE_EXPORTS_SAID}; {UNREAD_RE_EXPORTS}");
    }
    return format!(
        "{counted} re-export lines in {holding} files stand outside a mod.rs; {UNREAD_RE_EXPORTS}"
    );
}

// Check one captured round 6 reading against the counted results of its segment.
fn check_round_reading(
    output: &RoundReading,
    counted_codes: &[String],
    files_read: usize,
) {
    let mut holding_codes: Vec<&str> = Vec::new();
    for code in counted_codes {
        if !holding_codes
            .iter()
            .any(|held| return *held == code.as_str())
        {
            holding_codes.push(code.as_str());
        }
    }
    let counted: usize = counted_codes.len();
    assert_eq!(output.number, 6, "round number");
    assert_eq!(output.round, "split-flat-re-exports", "round name");
    assert_eq!(output.done, counted == 0, "round done");
    assert_eq!(output.read.count, files_read, "round files read");
    assert_eq!(output.read.noun, "source files", "round read noun");
    assert_eq!(
        output.reason,
        round_six_reason(counted, holding_codes.len()),
        "round reason"
    );
}

/// Replay every recorded call of one named test.
pub fn replay_calls(calls: &[CapturedCall]) {
    let mut counted_codes: Vec<String> = Vec::new();
    let mut files_read: usize = 0;
    for call in calls {
        match call {
            CapturedCall::TextOutside {
                input,
                output,
            } => {
                let blanked: String = blank_non_code_preserving_lines(&input.text);
                assert_eq!(blanked, *output, "blanked code");
                files_read += 1;
            }
            CapturedCall::ModuleShape {
                input,
                output,
            } => {
                let shape = module_shape_of(&input.text);
                assert_eq!(shape, *output, "module shape");
            }
            CapturedCall::ReExport {
                input,
                output,
            } => {
                let result: bool = re_exports_a_name_of_an_inline_module(ReExportPath {
                    code: &input.code,
                    at: input.at,
                    enclosing: input.enclosing,
                    shape: &input.shape,
                });
                assert_eq!(result, *output, "re-export path stays inside");
                if !result {
                    counted_codes.push(input.code.clone());
                }
            }
            CapturedCall::RoundSix {
                output,
            } => {
                check_round_reading(output, &counted_codes, files_read);
                counted_codes.clear();
                files_read = 0;
            }
        }
    }
}

/// Replay every captured call of one named test by its exact TypeScript name.
pub fn replay_named_case(name: &str) {
    let test = named_case(name);
    replay_calls(&test.calls);
}

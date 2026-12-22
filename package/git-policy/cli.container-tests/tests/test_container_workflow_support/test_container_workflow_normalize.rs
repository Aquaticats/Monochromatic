//! What:
//!  Path and run-id normalization shared by every replay comparison.
//! Why:
//!  The disposable root,
//!  random context names,
//!  evidence directory and run id
//!  vary between runs while every other captured byte must match.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replace root/context/evidence/run-id tokens before comparing captured outputs
//! ```

/// Import path type for the disposable root.
use std::path::Path;

/// Replace every occurrence of one prefix plus its alphanumeric suffix with a
/// token.
fn replace_prefixed_suffix(
    text: &str,
    prefix: &str,
    replacement: &str,
) -> String {
    let mut output: String = String::new();
    let mut cursor: usize = 0;
    while let Some(offset) = text[cursor..].find(prefix) {
        let start: usize = cursor + offset;
        output.push_str(&text[cursor..start]);
        let suffix_start: usize = start + prefix.len();
        let mut suffix_end: usize = suffix_start;
        for (position, character) in text[suffix_start..].char_indices() {
            if character.is_ascii_alphanumeric() {
                suffix_end = suffix_start + position + character.len_utf8();
                continue;
            }
            break;
        }
        if suffix_end > suffix_start {
            output.push_str(replacement);
            cursor = suffix_end;
            continue;
        }
        output.push_str(prefix);
        cursor = suffix_start;
    }
    output.push_str(&text[cursor..]);
    return output;
}

/// Normalize every disposable path token and the given run ids in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeText(text, root, runIds) { ... }
/// ```
pub fn normalize_text_with_runs(
    text: &str,
    root: &Path,
    run_ids: &[String],
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let mut value: String = text.replace(root_text.as_str(), "<ROOT>");
    let context_prefix: String = String::from(
        "<ROOT>/package/git-policy/cli/node_modules/.monochromatic/monochromatic-git-policy-cli-test-",
    );
    value = replace_prefixed_suffix(value.as_str(), context_prefix.as_str(), "<CONTEXT>");
    let base_prefix: String = String::from(
        "<ROOT>/package/git-policy/cli/node_modules/.monochromatic/monochromatic-git-policy-cli-base-",
    );
    value = replace_prefixed_suffix(value.as_str(), base_prefix.as_str(), "<BASE_CONTEXT>");
    let evidence_prefix: String =
        String::from("<ROOT>/package/git-policy/cli/target/verification/native-");
    value = replace_prefixed_suffix(value.as_str(), evidence_prefix.as_str(), "<EVIDENCE>");
    for run_id in run_ids {
        value = value.replace(run_id.as_str(), "<RUN>");
    }
    return value;
}

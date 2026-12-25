//! What:
//!  Path and run-id normalization shared by every replay comparison.
//! Why:
//!  The disposable root,
//!  random context names,
//!  evidence directory and run id vary between runs while every other captured byte must match.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replace root/context/evidence/run-id tokens before comparing captured outputs
//! ```

/// Import path type for the disposable root.
use std::path::Path;

/// Replace every occurrence of one prefix plus its alphanumeric suffix with a token.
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

/// The corpus order key of one line a gate's concurrent containers print.
///
/// What:
///  `Option<i32>` holds the position of one container's name or ID line in the corpus order,
///  and `None` for every other line;
///  its sibling a bare `i32` would need a separate check whether a line belongs to a container.
/// Why:
///  both containers start together,
///  so the order of their lines has no promise while the committed corpus records the suite's name,
///  Clippy's name,
///  the suite's ID and then Clippy's ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerIdentityLineKey(line: string): number | undefined { ... }
/// ```
fn container_identity_line_key(line: &str) -> Option<i32> {
    if line.starts_with("Gate container suite: name ") {
        return Some(0);
    }
    if line.starts_with("Gate container clippy: name ") {
        return Some(1);
    }
    if line.starts_with("Gate container suite: ID ") {
        return Some(2);
    }
    if line.starts_with("Gate container clippy: ID ") {
        return Some(3);
    }
    return None;
}

/// Put the lines of the gate's concurrent containers into the corpus order.
///
/// What:
///  splits the text into lines,
///  sorts each contiguous block of container name and ID lines by its corpus key,
///  and rejoins the lines with the newline the text ended with;
///  its sibling sorting every line would move unrelated log lines.
/// Why:
///  the workflow starts the suite and Clippy checks together,
///  so either check may print its name or ID first on a given host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reorderConcurrentContainerLines(text: string): string {
///   // sort each contiguous block of Gate container lines into corpus order
/// }
/// ```
pub fn reorder_concurrent_container_lines(text: &str) -> String {
    let ends_with_newline: bool = text.ends_with('\n');
    let without_tail: &str = match text.strip_suffix('\n') {
        Some(stripped) => stripped,
        None => text,
    };
    if without_tail.is_empty() {
        return text.to_owned();
    }
    let mut lines: Vec<String> = Vec::new();
    for line in without_tail.split('\n') {
        lines.push(line.to_owned());
    }
    let mut index: usize = 0;
    while index < lines.len() {
        if container_identity_line_key(lines[index].as_str()).is_none() {
            index += 1;
            continue;
        }
        let mut end: usize = index;
        while end < lines.len() && container_identity_line_key(lines[end].as_str()).is_some() {
            end += 1;
        }
        lines[index..end].sort_by(|left, right| {
            return container_identity_line_key(left.as_str())
                .cmp(&container_identity_line_key(right.as_str()));
        });
        index = end;
    }
    let mut output: String = lines.join("\n");
    if ends_with_newline {
        output.push('\n');
    }
    return output;
}

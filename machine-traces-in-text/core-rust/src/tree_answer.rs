//! What:
//!     Turns a `git grep` answer into places without keeping the matched text.
//! Why:
//!     The matched text holds a live machine's label,
//!     so only file and line stay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-tree.ts
//! ```

/// What:
///     Where one line of the branch's tree holds a machine's name.
/// Why:
///     The scan reports the place and never the text git printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreeLabelPlace = { readonly path: string; readonly line: number };
/// ```
pub struct TreeLabelPlace {
    /// The file the line stands in.
    pub path: String,
    /// The line number within that file.
    pub line: usize,
}

/// What:
///     Whether a text is a line number git wrote.
/// Why:
///     A path may itself hold a colon,
///     so the first number-only part ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isALineNumber('37'); // true
/// ```
fn is_a_line_number(text: &str) -> bool {
    if text.is_empty() || text.len() > 9 {
        return false;
    }
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///     The files and lines one `git grep` answer names.
/// Why:
///     Each answer line names a place,
///     and a colon inside a path stays part of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// treeLabelPlacesIn({ grepAnswer: 'HEAD:doc/a.txt:3:label', revision: 'HEAD' });
/// ```
pub fn tree_label_places_in(
    grep_answer: &str,
    revision: &str,
) -> Vec<TreeLabelPlace> {
    let mut places: Vec<TreeLabelPlace> = Vec::new();
    let prefix = format!("{revision}:");
    for answer_line in grep_answer.split('\n') {
        if answer_line.is_empty() || !answer_line.starts_with(prefix.as_str()) {
            continue;
        }
        let rest = &answer_line[prefix.len()..];
        let mut path_parts: Vec<&str> = Vec::new();
        for part in rest.split(':') {
            if is_a_line_number(part) {
                places.push(TreeLabelPlace {
                    path: path_parts.join(":"),
                    line: part.parse::<usize>().unwrap_or(0),
                });
                break;
            }
            path_parts.push(part);
        }
    }
    return places;
}

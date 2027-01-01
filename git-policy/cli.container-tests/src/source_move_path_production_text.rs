//! What:
//!  The file-name and production-text readers the rewrite steps share:
//!  which files only tests compile and how the production text drops `#[cfg(test)]` items.
//! Why:
//!  A layout rule reads production code only,
//!  so a test file answers no text and every gated item is skipped with its body.
//!  Captured from `isATestFile` and `productionTextOf` in `native-source-folder-move-the-files-a-move-rewrites.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { isATestFile, productionTextOf } from './native-source-folder-move-the-files-a-move-rewrites.ts';
//! ```

/// Import the refusal record and error.
use crate::source_move_path_types::{
    SourceMovePathError,
    SourceMovePathRefusal,
};

/// Whether one path is a file only tests compile,
/// which the crate's layout rules never read as a module of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isATestFile({ path });
/// ```
pub fn is_a_test_file(path: &str) -> bool {
    let segments: Vec<&str> = path.split('/').collect();
    let name: &str = segments.last().copied().unwrap_or("");
    if name.ends_with("_tests.rs") || name.ends_with("_test.rs") || name == "tests.rs" {
        return true;
    }
    let parents: &[&str] = &segments[..segments.len().saturating_sub(1)];
    return parents.contains(&"tests");
}

/// What:
///  `line_of` reads one line at a position,
///  and refuses with the sentence the TypeScript throws when the text holds no such line.
/// Why:
///  the text reader walks the lines it was handed and must report a missing line rather than drop it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (position >= lines.length) throw new SourceFolderMoveRefusalError(`a text the mover read holds no line ${position}`); return lines[position];
/// ```
fn line_of(
    lines: &[String],
    position: usize,
) -> Result<&String, SourceMovePathError> {
    return match lines.get(position) {
        Some(line) => Ok(line),
        None => Err(SourceMovePathError::Refusal(SourceMovePathRefusal {
            message: format!("a text the mover read holds no line {position}"),
        })),
    };
}

/// The text of one file as the crate's layout rules read it:
/// no test file at all,
/// and no item `#[cfg(test)]` gates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// productionTextOf({ text, path });
/// ```
pub fn production_text_of(
    text: &str,
    path: &str,
) -> Result<String, SourceMovePathError> {
    if is_a_test_file(path) {
        return Ok(String::new());
    }
    let mut kept: Vec<String> = Vec::new();
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| return line.to_string())
        .collect();
    let mut at: usize = 0;
    while at < lines.len() {
        let line: String = line_of(&lines, at)?.trim().to_string();
        if !line.starts_with("#[cfg(test)]") {
            kept.push(line_of(&lines, at)?.clone());
            at += 1;
            continue;
        }
        at += 1;
        while at < lines.len()
            && line_of(&lines, at)?.trim().starts_with("#[")
            && !line_of(&lines, at)?.contains('{')
            && !line_of(&lines, at)?.contains(';')
        {
            at += 1;
        }
        if at >= lines.len() {
            break;
        }
        at += 1;
        let mut open: i32 = 0;
        let mut scanned: usize = at - 1;
        while scanned < lines.len() {
            for character in line_of(&lines, scanned)?.chars() {
                if character == '{' {
                    open += 1;
                }
                if character == '}' {
                    open -= 1;
                }
            }
            if open <= 0 {
                break;
            }
            scanned += 1;
        }
        at = std::cmp::max(at, scanned + 1);
    }
    return Ok(kept.join("\n"));
}

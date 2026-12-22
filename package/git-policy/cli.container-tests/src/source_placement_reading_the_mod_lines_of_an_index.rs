//! What:
//!  The `mod` lines one index file's text declares beside itself and inside a body.
//! Why:
//!  Only a line at the index's own level declares a file of its folder;
//!  a `mod` line inside a body names a file of that body,
//!  and a line in a comment or text literal names nothing.
//!  Captured from `native-source-folder-placement-reading-the-mod-lines-of-an-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { modLinesOfAnIndex } from './native-source-folder-placement-reading-the-mod-lines-of-an-index.ts';
//! ```

/// Import the code blanker that removes comments and literals.
use crate::source_placement_code_regions::code_in;
/// Import line and word scanning.
use crate::source_placement_text_lines::{
    lines_of,
    words_of,
};
/// Import sorted sets for declared names.
use std::collections::BTreeSet;

/// The module name one line declares,
/// when the line is a `mod` declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleNameOf({ line }: { line: string }): { name?: string }
/// ```
fn module_name_of(line: &str) -> Option<String> {
    if !line.ends_with(';') {
        return None;
    }
    // The names the line spells, of which `mod` stands second to last.
    let words: Vec<String> = words_of(line);
    let count: usize = words.len();
    if count < 2 {
        return None;
    }
    if words[count - 2] != "mod" {
        return None;
    }
    return Some(words[count - 1].clone());
}

/// How many more `{` than `}` one line holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bracesOpenedLessClosedBy({ line }: { line: string }): number {
///   return line.split('{').length - line.split('}').length;
/// }
/// ```
fn braces_opened_less_closed_by(line: &str) -> isize {
    // The number of opening braces and of closing braces.
    let opens: isize = line.split('{').count() as isize;
    let closes: isize = line.split('}').count() as isize;
    return opens - closes;
}

/// The module names an index declares beside itself and the ones only a body declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modLinesOfAnIndex({ text }: { text: string }): { declared: Set<string>; insideABody: Set<string> }
/// ```
pub fn mod_lines_of_an_index(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    // The names declared beside the index.
    let mut declared: BTreeSet<String> = BTreeSet::new();
    // The names only a body of the index's own text declares.
    let mut inside_a_body: BTreeSet<String> = BTreeSet::new();
    // The index's code, one line at a time.
    let code: String = code_in(text);
    // How many braces stand open at this line's start.
    let mut braces_open: isize = 0;
    for line in lines_of(&code) {
        // The line without its indentation.
        let trimmed: &str = line.trim();
        if let Some(name) = module_name_of(trimmed) {
            if braces_open == 0 {
                declared.insert(name);
            } else {
                inside_a_body.insert(name);
            }
        }
        braces_open += braces_opened_less_closed_by(trimmed);
    }
    return (declared, inside_a_body);
}

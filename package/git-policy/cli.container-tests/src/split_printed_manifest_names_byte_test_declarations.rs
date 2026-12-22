//! What:
//!  Every declaration of one of the eight byte-test names one source text holds.
//! Why:
//!  Round eight counts declarations by name in every source file,
//!  including declarations written inside comments and text literals,
//!  and reads each declared parameter and one-line call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { byteTestDeclarationsIn } from './the-crate-split-rounds-left-byte-test-declarations.ts';
//! ```

/// Re-export the code blanker that reads a signature as code.
pub use crate::source_placement_code_regions::code_in;
/// Import the shared line splitter and word scanner.
use crate::source_placement_text_lines::{
    lines_of,
    words_of,
};
/// Re-export the declaration records and names the group publishes.
pub use crate::split_printed_manifest_names_byte_test_code_regions::{
    BYTE_TEST_NAMES,
    ByteTestCall,
    ByteTestDeclaration,
};
/// Import the missing declaration-behavior readers.
use crate::split_printed_manifest_names_byte_test_code_regions::{
    DECLARES,
    body_closes_at,
    body_opens_at,
    call_of_body,
    is_one_signature,
    parameter_in,
};

/// What:
///  Every declaration of one of the eight names one source text holds,
///  in the order the text writes them.
/// Why:
///  Round eight reads each source text once and counts every declaration it finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteTestDeclarationsIn({ text }: { text: string }): readonly ByteTestDeclaration[]
/// ```
pub fn byte_test_declarations_in(text: &str) -> Vec<ByteTestDeclaration> {
    // The text's lines, split at each newline.
    let lines: Vec<String> = lines_of(text);
    // Where each line begins in the text, the first at its own start.
    let mut starts: Vec<usize> = vec![0];
    for line in &lines {
        // Where the previous line begins.
        let previous: usize = starts.last().copied().unwrap_or(0);
        starts.push(previous + line.len() + 1);
    }
    // The declarations found so far.
    let mut declarations: Vec<ByteTestDeclaration> = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        // Where this line begins in the text.
        let line_start: usize = starts[line_index];
        // The names this line spells.
        let words: Vec<String> = words_of(line);
        for index in 0..words.len().saturating_sub(1) {
            if words[index] != DECLARES {
                continue;
            }
            // The name written after the declaration keyword.
            let name: &String = &words[index + 1];
            if !BYTE_TEST_NAMES.contains(&name.as_str()) {
                continue;
            }
            // Where a body opens after this declaration's line.
            let open: Option<usize> = body_opens_at(text, line_start);
            // The code between this declaration's line and that opening brace.
            let signature: String = match open {
                Some(open_at) => code_in(&text[line_start..open_at]),
                None => String::new(),
            };
            // Where that body closes, when the text between them is one declaration's signature.
            let close: Option<usize> = match open {
                Some(open_at) if is_one_signature(signature.as_str()) => {
                    body_closes_at(text, open_at)
                }
                _ => None,
            };
            // The name of the parameter the declaration takes.
            let parameter: String = match close {
                Some(_) => parameter_in(signature.as_str()),
                None => String::new(),
            };
            // The one call the declaration's body holds, when the body is one call.
            let call: Option<ByteTestCall> = match (open, close) {
                (Some(open_at), Some(close_at)) => {
                    call_of_body(&text[open_at + 1..close_at], parameter.as_str())
                }
                _ => None,
            };
            declarations.push(ByteTestDeclaration {
                name: name.clone(),
                parameter,
                call,
            });
        }
    }
    return declarations;
}

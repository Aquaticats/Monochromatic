//! What:
//!  Counting the re-export lines one file's text writes outside its inline
//!  module bodies.
//! Why:
//!  Round six counts one kind of defect over the crate and every lifted
//!  package,
//!  blanking comments and literals first and excusing a path that stays inside
//!  an inline module body.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function reExportLinesOf({ text }): number
//! ```

/// Import the module shape reader.
use crate::split_module_exports_inline_modules_in_a_text::module_shape_of;
/// Import the inline-module re-export path reader.
use crate::split_module_exports_whether_a_path_stays_inside_a_body::{
    ReExportPath,
    re_exports_a_name_of_an_inline_module,
};
/// Import the shared line splitter.
use crate::split_syntax_in_code_lines::lines_of;
/// Import the re-export path and blanking scanners.
use crate::split_syntax_in_code_scans::{
    re_exported_path_of,
    text_outside_its_comments_and_literals,
};

/// What:
///  How many lines of one file's text re-export another file's name.
/// Why:
///  A line inside a comment or literal is no statement,
///  and a path that stays inside an inline module body names no other file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counted = reExportLinesOf({ text });
/// ```
pub fn re_export_lines_of(text: &str) -> usize {
    // The file's code with comments and literals blanked.
    let code: String = text_outside_its_comments_and_literals(text);
    // The module declarations and per-line bodies of that code.
    let shape = module_shape_of(code.as_str());
    // How many lines outside an inline module body re-export.
    let mut counted: usize = 0;
    for (index, line) in lines_of(code.as_str()).iter().enumerate() {
        // The path the line re-exports, when its line opens one.
        let written = re_exported_path_of(line.as_str());
        let Some(path) = written else {
            continue;
        };
        // Where that path begins in the whole code.
        let line_start: usize = shape.offset_of_line.get(index).copied().unwrap_or(0);
        // The bracket body the line starts inside.
        let enclosing: isize = shape.enclosing_of_line.get(index).copied().unwrap_or(-1);
        // Whether the path is certain to stay inside inline module bodies.
        let stays: bool = re_exports_a_name_of_an_inline_module(ReExportPath {
            code: code.as_str(),
            at: line_start + path.at,
            enclosing,
            shape: &shape,
        });
        if !stays {
            counted += 1;
        }
    }
    return counted;
}

//! What:
//!  Validate a single atomic processor group,
//!  including virtual-to-empty rewrites.
//! Why:
//!  Empty virtual content is allowed;
//!  the existing host edit engine still refuses an empty real file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Validate sorted byte intervals, then append original slices and replacements once.
//! ```

/// Import exact byte edits and immutable processor failures.
use crate::edits::Fix;
/// Map failures to the original host before returning.
use crate::processors_model::{
    Mapping,
    ProcessorError,
};
/// Count the bytes a test build copies,
/// so a cost control reads work instead of seconds.
#[cfg(test)]
use crate::counted_work;

/// Return a borrowed edit's byte sort key without capturing a function-local variable.
fn edit_key(edit: &&crate::edits::Edit) -> (usize, usize) {
    return (edit.start, edit.end);
}

/// Validate one fix and return its edits in source order.
fn ordered_checked<'fix>(
    mapping: &Mapping,
    fix: &'fix Fix,
) -> Result<Vec<&'fix crate::edits::Edit>, ProcessorError> {
    // Retain references rather than copying replacement strings; sorting never changes caller order.
    let mut ordered: Vec<&crate::edits::Edit> = fix.edits.iter().collect();
    ordered.sort_by_key(edit_key);
    let mut previous_start: Option<usize> = None;
    let mut cursor: usize = 0;
    for edit in &ordered {
        if edit.start > edit.end
            || edit.end > mapping.text.len()
            || !mapping.text.is_char_boundary(edit.start)
            || !mapping.text.is_char_boundary(edit.end)
        {
            return Err(mapping
                .error("Processor fix has an invalid byte range or splits a UTF-8 character."));
        }
        if previous_start == Some(edit.start) || edit.start < cursor {
            return Err(
                mapping.error("Processor fix contains overlapping edits in one atomic group.")
            );
        }
        for boundary in [edit.start, edit.end] {
            if boundary > 0
                && mapping.text.as_bytes().get(boundary) == Some(&b'\n')
                && mapping.text.as_bytes()[boundary - 1] == b'\r'
            {
                return Err(mapping.error("Processor fix splits an authored CRLF newline."));
            }
        }
        cursor = edit.end;
        previous_start = Some(edit.start);
    }
    return Ok(ordered);
}

/// Refuse malformed,
///  internally overlapping or CRLF-bisecting virtual edits,
///  without building the rewritten text.
pub(crate) fn validate(
    mapping: &Mapping,
    fix: &Fix,
) -> Result<(), ProcessorError> {
    let _checked: Vec<&crate::edits::Edit> = ordered_checked(mapping, fix)?;
    return Ok(());
}

/// Refuse malformed,
///  internally overlapping or CRLF-bisecting virtual edits.
pub(crate) fn rewrite(
    mapping: &Mapping,
    fix: &Fix,
) -> Result<String, ProcessorError> {
    let ordered: Vec<&crate::edits::Edit> = ordered_checked(mapping, fix)?;
    let mut cursor: usize = 0;
    let mut output: String = String::with_capacity(mapping.text.len());
    for edit in ordered {
        output.push_str(&mapping.text[cursor..edit.start]);
        output.push_str(edit.replacement.as_str());
        cursor = edit.end;
    }
    output.push_str(&mapping.text[cursor..]);
    #[cfg(test)]
    counted_work::note_rewrite_bytes(output.len());
    return Ok(output);
}

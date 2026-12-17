//! What:
//!  The anchored values a workflow walk remembers and the aliases that refer to them.
//! Why:
//!  GitHub Actions reads anchors and aliases in workflow and action files,
//!  and refuses a merge key or an alias whose anchor is not written earlier;
//!  the line walk keeps only what it needs to resolve them without a YAML parser.

/// Import the physical line record for block extent reads.
use crate::workflow_lines::Line;
/// Import the records an anchor can hold.
use crate::workflow_model::{
    RunBody,
    Shell,
    WalkError,
};
/// Import the map that names each anchor.
use std::collections::HashMap;

/// What one anchor names.
#[derive(Clone, Debug)]
pub(crate) enum AnchorTarget {
    /// A block node whose lines start after the anchor's line.
    Block {
        /// Index of the line that carries the anchor.
        line: usize,
        /// Column of the key or dash the anchor follows.
        column: usize,
    },
    /// A scalar value on the anchor's own line.
    Scalar {
        /// The visible value without its comment.
        text: String,
        /// Host byte offset of the value.
        offset: usize,
    },
    /// A `run:` script.
    Run(
        /// What:
        ///  the script text and the byte ranges it came from.
        /// Why:
        ///  an aliased `run:` uses this script in place of writing it again.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// RunBody
        /// ```
        RunBody,
    ),
    /// A `shell:` value.
    Shell(
        /// What:
        ///  the shell value and where it was written.
        /// Why:
        ///  an aliased `shell:` uses this value in place of writing it again.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// Shell
        /// ```
        Shell,
    ),
    /// A job mapping.
    Job {
        /// Index of the job in the workflow's job list.
        index: usize,
    },
    /// A sequence item step mapping.
    Step {
        /// Index of the step in the workflow's step list.
        index: usize,
    },
}

/// The anchors seen so far in document order.
#[derive(Debug)]
pub(crate) struct Anchors {
    /// Anchor name to what it labels.
    by_name: HashMap<String, AnchorTarget>,
}

/// Anchor bookkeeping.
impl Anchors {
    /// Start with no anchors.
    pub(crate) fn new() -> Anchors {
        return Anchors {
            by_name: HashMap::new(),
        };
    }

    /// Remember one anchor;
    /// YAML requires it before any alias to it.
    pub(crate) fn record(
        &mut self,
        name: &str,
        target: AnchorTarget,
    ) {
        let _ = self.by_name.insert(String::from(name), target);
    }

    /// Resolve an alias or refuse it at its host offset.
    pub(crate) fn resolve(
        &self,
        name: &str,
        offset: usize,
    ) -> Result<&AnchorTarget, WalkError> {
        let Some(target) = self.by_name.get(name) else {
            return Err(missing_alias(offset, name));
        };
        return Ok(target);
    }
}

/// Build the refusal for an alias with no earlier anchor.
pub(crate) fn missing_alias(
    offset: usize,
    name: &str,
) -> WalkError {
    return WalkError {
        offset,
        message: format!(
            "this alias `*{name}` names no anchor written earlier in the file; GitHub Actions refuses an alias without its anchor"
        ),
    };
}

/// Build the refusal for a merge key GitHub Actions does not support.
pub(crate) fn merge_key(offset: usize) -> WalkError {
    return WalkError {
        offset,
        message: String::from(
            "GitHub Actions does not support the YAML merge key `<<`; write the keys out instead of merging a mapping",
        ),
    };
}

/// What:
///  The first line index after the block that follows an anchored line.
/// Why:
///  The lines below are walked once at the anchor,
///  and an alias later copies only the steps or facts those lines produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockEnd(lines: Line[], line: number, column: number): number;
/// ```
pub(crate) fn block_end(
    lines: &[Line<'_>],
    line: usize,
    column: usize,
) -> usize {
    let mut index: usize = line + 1;
    while index < lines.len() {
        let current: &Line<'_> = &lines[index];
        if current.is_skippable() {
            index += 1;
            continue;
        }
        if current.indent < column {
            break;
        }
        if current.indent == column && !current.text.starts_with('-') {
            break;
        }
        index += 1;
    }
    return index;
}

/// What:
///  The host byte range of the lines under an anchored key.
/// Why:
///  Steps cloned at an alias keep the anchor's own offsets,
///  so every finding is reported where its text stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockByteRange(lines: Line[], line: number, column: number): [number, number];
/// ```
pub(crate) fn block_byte_range(
    lines: &[Line<'_>],
    line: usize,
    column: usize,
) -> (usize, usize) {
    let finish_index: usize = block_end(lines, line, column);
    let start: usize = lines[line].end;
    let stop: usize = if finish_index < lines.len() {
        lines[finish_index].start
    } else if let Some(last) = lines.last() {
        last.end
    } else {
        start
    };
    return (start, stop);
}

/// What:
///  The lowercased text of the lines under an anchored key.
/// Why:
///  An alias used as `runs-on` stands for the anchored runner text,
///  and the Windows check reads the same lowercased words as the key itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockText(lines: Line[], line: number, column: number): string;
/// ```
pub(crate) fn block_text(
    lines: &[Line<'_>],
    line: usize,
    column: usize,
) -> String {
    let finish_index: usize = block_end(lines, line, column);
    let mut text: String = String::new();
    for current in &lines[line + 1..finish_index] {
        if current.is_skippable() {
            continue;
        }
        text.push(' ');
        text.push_str(current.text.to_ascii_lowercase().as_str());
    }
    return text.trim().to_string();
}

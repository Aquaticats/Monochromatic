//! What:
//!  The body of one old index read into carried `mod` lines and `use` items.
//! Why:
//!  A `mod` line's block is every comment,
//!  doc and attribute directly above it,
//!  and a `use` item runs to the line closing its braces and ending with `;`.
//!  Every other line becomes one finding with one of the three reasons.
//!  Captured from `native-one-index-per-target-folder-reading-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readBody } from './native-one-index-per-target-folder-reading-the-body.ts';
//! ```

/// Import the line readers for declarations and use items.
use crate::source_placement_old_index_lines::{
    UseItem,
    mod_declaration_of,
    read_use_item,
    use_line_of,
    use_module_of,
};
/// Import body item,
/// finding and reason records.
use crate::source_placement_old_index_parts::{
    LineFinding,
    OldItem,
    OldModItem,
    OldUseItem,
    UnsplitReason,
};

/// Whether a line is a comment or attribute line that stands above an item.
fn is_comment_or_attribute(line: &str) -> bool {
    let text: &str = line.trim();
    return text.starts_with("//") || text.starts_with("#[") || text.starts_with("#![");
}

/// The items and findings of one old index's body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BodyReading = { items: OldItem[]; findings: LineFinding[] };
/// ```
pub struct BodyReading {
    /// The carried items in old order.
    pub items: Vec<OldItem>,
    /// The findings in line order.
    pub findings: Vec<LineFinding>,
}

/// Read the old index's body into carried items and findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBody({ lines, from }: { lines: string[]; from: number }): BodyReading
/// ```
pub fn read_body(
    lines: &[String],
    from: usize,
) -> BodyReading {
    // The carried items in old order.
    let mut items: Vec<OldItem> = Vec::new();
    // The findings in line order.
    let mut findings: Vec<LineFinding> = Vec::new();
    // Every comment, doc and attribute line above the next item.
    let mut block: Vec<String> = Vec::new();
    // The position of the first line of the block, or None when none is open.
    let mut block_start: Option<usize> = None;
    // The position of the next line to read.
    let mut position: usize = from;
    while position < lines.len() {
        let line: &str = lines[position].as_str();
        // The line's number, counting the file's first line as 1.
        let number: usize = position + 1;
        if line.trim().is_empty() {
            block.clear();
            block_start = None;
            position += 1;
            continue;
        }
        if is_comment_or_attribute(line) {
            if block_start.is_none() {
                block_start = Some(position);
            }
            block.push(line.to_string());
            position += 1;
            continue;
        }
        // The module this line declares, when it declares one.
        let declaration: String = mod_declaration_of(line);
        if !declaration.is_empty() {
            items.push(OldItem::Mod(OldModItem {
                line: number,
                declaration: line.to_string(),
                block: block.clone(),
                name: declaration,
            }));
            block.clear();
            block_start = None;
            position += 1;
            continue;
        }
        // What this line says about being a `use` item.
        let use_line = use_line_of(line);
        if !use_line.is_use {
            findings.push(LineFinding {
                line: number,
                text: line.to_string(),
                block: block.clone(),
                reason: UnsplitReason::CodeInTheIndex,
            });
            block.clear();
            block_start = None;
            position += 1;
            continue;
        }
        // The whole `use` item this line opens.
        let item = read_use_item(lines, position);
        match item {
            UseItem::Unclosed {
                lines: item_lines,
            } => {
                findings.push(LineFinding {
                    line: number,
                    text: item_lines.join("\n"),
                    block: block.clone(),
                    reason: UnsplitReason::CannotBeRead,
                });
                block.clear();
                block_start = None;
                position += item_lines.len();
            }
            UseItem::Closed {
                lines: item_lines,
                end,
            } => {
                // The module the item names first.
                let module: String = use_module_of(&item_lines);
                if use_line.is_public {
                    items.push(OldItem::Use(OldUseItem {
                        line: number,
                        block: block.clone(),
                        module,
                        lines: item_lines,
                    }));
                } else {
                    findings.push(LineFinding {
                        line: number,
                        text: item_lines.join("\n"),
                        block: block.clone(),
                        reason: UnsplitReason::CodeInTheIndex,
                    });
                }
                block.clear();
                block_start = None;
                position = end;
            }
        }
    }
    if let Some(start) = block_start {
        let mut trailing: usize = start;
        while trailing < lines.len() {
            findings.push(LineFinding {
                line: trailing + 1,
                text: lines[trailing].clone(),
                block: Vec::new(),
                reason: UnsplitReason::CannotBeRead,
            });
            trailing += 1;
        }
    }
    return BodyReading {
        items,
        findings,
    };
}

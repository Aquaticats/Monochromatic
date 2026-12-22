//! What:
//!  The body of one old index read into its carried `mod` lines and `use` items,
//!  and every other line as one finding.
//! Why:
//!  An index body may hold comments,
//!  attributes,
//!  declarations and code;
//!  the splitter carries only valid public `mod` and `use` items and refuses every other line with its whole text.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-reading-the-body.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readBody } from './native-one-index-per-target-folder-reading-the-body.ts';
//! ```

/// Import the line readers that recognize declarations,
/// attributes and use items.
use crate::module_index_line_declarations::{
    mod_declaration_of,
    read_use_item,
    use_line_of,
    use_module_of,
};
/// Import the line readers' answer types.
use crate::module_index_line_text::{
    UseItem,
    UseLine,
};
/// Import the old item and finding record types.
use crate::module_index_parts::{
    LineFinding,
    OldItem,
    UnsplitReason,
};
/// Import the typed body answer.
use crate::module_index_reading_parts::ReadBodyAnswer;

/// Whether one line is a comment or an attribute,
/// which stands above the item it belongs to.
fn is_comment_or_attribute(line: &str) -> bool {
    let text: &str = line.trim();
    return text.starts_with("//") || text.starts_with("#[") || text.starts_with("#![");
}

/// Reads the old index's body into its carried `mod` lines and `use` items,
/// and every other line as a finding.
pub fn read_body(
    lines: &[String],
    from: usize,
) -> ReadBodyAnswer {
    let mut items: Vec<OldItem> = Vec::new();
    let mut findings: Vec<LineFinding> = Vec::new();
    let mut block: Vec<String> = Vec::new();
    let mut block_start: Option<usize> = None;
    let mut position: usize = from;
    while position < lines.len() {
        let line: &String = &lines[position];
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
            block.push(line.clone());
            position += 1;
            continue;
        }
        let declaration: String = mod_declaration_of(line);
        if !declaration.is_empty() {
            items.push(OldItem::Mod {
                line: number,
                declaration: line.clone(),
                block: block.clone(),
                name: declaration,
            });
            block.clear();
            block_start = None;
            position += 1;
            continue;
        }
        let use_line: UseLine = use_line_of(line);
        if !use_line.is_use {
            findings.push(LineFinding {
                line: number,
                text: line.clone(),
                block: block.clone(),
                reason: UnsplitReason::CodeInTheIndex,
            });
            block.clear();
            block_start = None;
            position += 1;
            continue;
        }
        let item: UseItem = read_use_item(lines, position);
        match item {
            UseItem::Unclosed {
                lines: item_lines,
            } => {
                let item_text: String = item_lines.join("\n");
                findings.push(LineFinding {
                    line: number,
                    text: item_text,
                    block: block.clone(),
                    reason: UnsplitReason::CannotBeRead,
                });
                block.clear();
                block_start = None;
                let after_item: usize = position + item_lines.len();
                position = after_item;
            }
            UseItem::Closed {
                lines: item_lines,
                end,
            } => {
                let item_text: String = item_lines.join("\n");
                if use_line.is_public {
                    let module: String = use_module_of(item_lines.as_slice());
                    items.push(OldItem::Use {
                        line: number,
                        block: block.clone(),
                        lines: item_lines,
                        module,
                    });
                } else {
                    findings.push(LineFinding {
                        line: number,
                        text: item_text,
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
    return ReadBodyAnswer {
        items,
        findings,
    };
}

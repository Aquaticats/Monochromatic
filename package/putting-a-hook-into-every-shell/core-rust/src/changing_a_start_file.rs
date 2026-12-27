//! What:
//! Adds one tool's line to the text of a start file and takes it out again.
//! Why:
//! The bytes of a person's file must come back exactly when the line goes,
//! and before-enter must stay after every other hook.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function addTheLine(tool: Tool, shell: Shell, text: string): string;
//! function removeTheLine(tool: Tool, shell: Shell, text: string): string;
//! ```

/// What:
/// The tool and its line.
/// Why:
/// The comment and the line are both written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tool } from './a_tool_with_a_hook.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;

/// What:
/// The shells and their syntax.
/// Why:
/// Each shell recognizes its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from './the_shells.ts';
/// ```
use crate::the_shells::Shell;

/// What:
/// The line of a shell and the checks that recognize lines.
/// Why:
/// The text functions only move bytes around lines that are already known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isABeforeEnterLine, isALineOfTool, isTheCurrentLineOfTool, lineFor } from './the_line_of_a_shell.ts';
/// ```
use crate::the_line_of_a_shell::{
    is_a_before_enter_line,
    is_a_line_of_tool,
    is_the_current_line_of_tool,
    line_for,
};

/// What:
/// Whether the current line of this tool is already in the text.
/// Why:
/// Adding it twice leaves the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isThere = (tool: Tool, shell: Shell, text: string): boolean =>
///   text.split('\n').some((line) => isTheCurrentLineOfTool(tool, shell, line));
/// ```
pub fn is_the_line_there(
    tool: &Tool,
    shell: Shell,
    text: &str,
) -> bool {
    return text
        .lines()
        .any(|line| return is_the_current_line_of_tool(tool, shell, line));
}

/// What:
/// Whether any line of this tool is in the text,
/// in its current form or an earlier one.
/// Why:
/// Removing and replacing have to see an old line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAnyThere = (tool: Tool, shell: Shell, text: string): boolean =>
///   text.split('\n').some((line) => isALineOfTool(tool, shell, line));
/// ```
pub fn is_any_line_of_tool_there(
    tool: &Tool,
    shell: Shell,
    text: &str,
) -> bool {
    return text
        .lines()
        .any(|line| return is_a_line_of_tool(tool, shell, line));
}

/// What:
/// Where the block of before-enter begins,
/// with comments directly above its line.
/// `None` means this text has no before-enter line for this shell.
/// Why:
/// A new line goes in front of that block so before-enter stays last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeEnterBlockStart(shell: Shell, text: string): number | undefined
/// ```
fn before_enter_block_start(
    shell: Shell,
    text: &str,
) -> Option<usize> {
    let mut starts: Vec<usize> = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    let mut offset: usize = 0;
    for line in text.split_inclusive('\n') {
        starts.push(offset);
        lines.push(line);
        offset += line.len();
    }
    let mut found: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        if is_a_before_enter_line(shell, line) {
            found = Some(index);
            break;
        }
    }
    let mut index: usize = found?;
    while index > 0 && lines[index - 1].trim_start().starts_with('#') {
        index -= 1;
    }
    return starts.get(index).copied();
}

/// What:
/// Whether the last line of this text that is not blank is a before-enter line for this shell.
/// Why:
/// Before-enter has to stay last,
/// and its own line is moved there when it stands earlier in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beforeEnterIsLast = (shell: Shell, text: string): boolean => {
///   const lines = text.split('\n').map((line) => line.trim()).filter((line) => line !== '');
///   return lines.length > 0 && isABeforeEnterLine(shell, lines[lines.length - 1]);
/// };
/// ```
fn before_enter_is_last(
    shell: Shell,
    text: &str,
) -> bool {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| return line.trim())
        .filter(|line| return !line.is_empty())
        .collect();
    return match lines.last() {
        Some(last) => is_a_before_enter_line(shell, last),
        None => false,
    };
}

/// What:
/// Whether a line stands inside of something that begins above it,
/// which its indentation tells.
/// Why:
/// Somebody put a line of a tool into a block of their own,
/// for example into an `if`.
/// Without the line the block may be empty,
/// and bash and zsh refuse a file with an empty block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standsInABlock = (line: string): boolean => line.startsWith(' ') || line.startsWith('\t');
/// ```
fn stands_in_a_block(line: &str) -> bool {
    return line.starts_with([' ', '\t']);
}

/// What:
/// The text with every line of this tool taken out,
/// and its comment and the empty line that was put before it.
/// Why:
/// A hand-written line goes too,
/// and the file is then as it was before.
/// Only a line inside of a block stays,
/// and the caller tells the person about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheLine(tool: Tool, shell: Shell, text: string): string
/// ```
pub fn remove_the_line(
    tool: &Tool,
    shell: Shell,
    text: &str,
) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut removed_any: bool = false;
    let mut removed_at_end: bool = false;
    let mut last_popped_a_comment: bool = false;
    let mut last_popped_a_blank: bool = false;
    for line in &lines {
        if !is_a_line_of_tool(tool, shell, line) || stands_in_a_block(line) {
            if removed_any {
                removed_at_end = false;
            }
            kept.push(line);
            continue;
        }
        removed_any = true;
        removed_at_end = true;
        last_popped_a_comment = false;
        last_popped_a_blank = false;
        if let Some(above) = kept.last()
            && above.trim_end() == tool.comment
        {
            kept.pop();
            last_popped_a_comment = true;
        }
        if last_popped_a_comment
            && let Some(above) = kept.last()
            && above.trim().is_empty()
        {
            kept.pop();
            last_popped_a_blank = true;
        }
    }
    if !removed_any {
        return text.to_owned();
    }
    let mut result: String = kept.concat();
    // A file that ended without a line break got one from the added block, so it goes again.
    if removed_at_end
        && last_popped_a_comment
        && !last_popped_a_blank
        && let Some(above) = kept.last()
        && !above.trim().is_empty()
        && above.ends_with('\n')
    {
        result.pop();
    }
    return result;
}

/// What:
/// The text with the tool's comment and line added.
/// It adds nothing when the current line is already there,
/// and replaces an earlier command's line with the current one.
/// Why:
/// The block goes in front of before-enter,
/// and otherwise at the end of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addTheLine(tool: Tool, shell: Shell, text: string): string
/// ```
pub fn add_the_line(
    tool: &Tool,
    shell: Shell,
    text: &str,
) -> String {
    let line: String = line_for(tool, shell);
    if is_the_line_there(tool, shell, text) {
        let must_move: bool =
            is_a_before_enter_line(shell, &line) && !before_enter_is_last(shell, text);
        if !must_move {
            return text.to_owned();
        }
    }
    let cleaned: String = if is_any_line_of_tool_there(tool, shell, text) {
        remove_the_line(tool, shell, text)
    } else {
        text.to_owned()
    };
    let block: String = format!("{}\n{line}\n", tool.comment);
    if let Some(offset) = before_enter_block_start(shell, &cleaned) {
        let before: &str = &cleaned[..offset];
        let after: &str = &cleaned[offset..];
        if before.is_empty() {
            return format!("{block}{after}");
        }
        return format!("{before}\n{block}{after}");
    }
    if cleaned.is_empty() {
        return block;
    }
    return format!("{cleaned}\n{block}");
}

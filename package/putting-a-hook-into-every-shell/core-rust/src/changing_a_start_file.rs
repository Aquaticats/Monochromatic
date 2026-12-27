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
/// The sign that Windows editors put at the start of a file to say which bytes its letters use.
/// It is the character `U+FEFF`,
/// which has no width and stands before the first letter.
/// Why:
/// The sign stays at the start when the lines of a tool come and go,
/// and no line may be put in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_ORDER_MARK = '\uFEFF';
/// ```
const BYTE_ORDER_MARK: &str = "\u{feff}";

/// What:
/// Splits `text` into the sign at its start and the rest.
/// The first part is empty when the text has no sign.
/// Why:
/// Lines and offsets are counted in the rest,
/// so the sign can never become a part of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitByteOrderMark(text: string): [string, string] {
///   return text.startsWith('\uFEFF') ? ['\uFEFF', text.slice(1)] : ['', text];
/// }
/// ```
fn split_byte_order_mark(text: &str) -> (&str, &str) {
    // What:
    // `strip_prefix` answers the rest of the text only when the sign is there.
    // Why:
    // A text without the sign is one case,
    // and both cases give back the sign and the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.startsWith(BYTE_ORDER_MARK) ? [BYTE_ORDER_MARK, text.slice(1)] : ['', text];
    // ```
    return match text.strip_prefix(BYTE_ORDER_MARK) {
        Some(rest) => (BYTE_ORDER_MARK, rest),
        None => ("", text),
    };
}

/// What:
/// The line end that `text` uses between its lines.
/// It is `\r\n` when a line of the text uses it,
/// and `\n` otherwise.
/// Why:
/// What is added to a file of Windows must use its line ends,
/// and a new file gets the line end of Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineEndingOf = (text: string): string => text.includes('\r\n') ? '\r\n' : '\n';
/// ```
fn line_ending_of(text: &str) -> &'static str {
    if text.contains("\r\n") {
        return "\r\n";
    }
    return "\n";
}

/// What:
/// Takes the last line end off `text`,
/// whether it is one byte or two.
/// Why:
/// A line break that was added with a block must go again when that block goes,
/// and a file of Windows ends its lines with two bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeBackTheLineEnding(text: { value: string }): void {
///   if (text.value.endsWith('\r\n')) text.value = text.value.slice(0, -2);
///   else if (text.value.endsWith('\n')) text.value = text.value.slice(0, -1);
/// }
/// ```
fn take_back_the_line_ending(text: &mut String) {
    if text.ends_with("\r\n") {
        text.truncate(text.len() - 2);
        return;
    }
    if text.ends_with('\n') {
        text.truncate(text.len() - 1);
    }
}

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
    // What:
    // The sign at the start is no part of the first line.
    // Why:
    // A line found behind the sign must still be recognized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, body] = splitByteOrderMark(text);
    // ```
    let (_mark, body): (&str, &str) = split_byte_order_mark(text);
    // What:
    // Each line of the body is checked for the current line of the tool.
    // Why:
    // A plain loop says which parameters the check reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of body.split('\n')) if (isTheCurrentLineOfTool(tool, shell, line)) return true;
    // return false;
    // ```
    for line in body.lines() {
        if is_the_current_line_of_tool(tool, shell, line) {
            return true;
        }
    }
    return false;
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
    // What:
    // The sign at the start is no part of the first line.
    // Why:
    // An earlier line behind the sign must still be recognized and replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, body] = splitByteOrderMark(text);
    // ```
    let (_mark, body): (&str, &str) = split_byte_order_mark(text);
    // What:
    // Each line of the body is checked for any line of the tool.
    // Why:
    // A plain loop says which parameters the check reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of body.split('\n')) if (isALineOfTool(tool, shell, line)) return true;
    // return false;
    // ```
    for line in body.lines() {
        if is_a_line_of_tool(tool, shell, line) {
            return true;
        }
    }
    return false;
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
    // What:
    // The lines of the text that are not empty, trimmed.
    // Why:
    // The last one says whether before-enter stands at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = text.split('\n').map((line) => line.trim()).filter((line) => line !== '');
    // ```
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed);
        }
    }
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
    // What:
    // The sign at the start is set aside and comes back untouched.
    // Why:
    // Removing a line must give back the bytes of the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, body] = splitByteOrderMark(text);
    // ```
    let (mark, body): (&str, &str) = split_byte_order_mark(text);
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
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
        take_back_the_line_ending(&mut result);
    }
    return format!("{mark}{result}");
}

/// What:
/// The text with the tool's comment and line added.
/// It adds nothing when the current line is already there,
/// replaces an earlier command's line with the current one,
/// and moves a before-enter line that stands earlier to the end.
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
    // What:
    // The sign at the start stays apart from the body that lines are counted in.
    // Why:
    // A line behind the sign is still found,
    // and the new block goes behind the sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, body] = splitByteOrderMark(text);
    // ```
    let (mark, body): (&str, &str) = split_byte_order_mark(text);
    let line: String = line_for(tool, shell);
    if is_the_line_there(tool, shell, body) {
        // What:
        // Whether the current before-enter line has to move to the end of the file.
        // Why:
        // Before-enter has to stay behind every other hook,
        // even when its line already stands in the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mustMove = isABeforeEnterLine(shell, line) && !beforeEnterIsLast(shell, body);
        // ```
        let must_move: bool =
            is_a_before_enter_line(shell, &line) && !before_enter_is_last(shell, body);
        if !must_move {
            return text.to_owned();
        }
    }
    // What:
    // The body without an earlier line of this tool or its moved line.
    // Why:
    // Replacing and moving both take the old block out before the new one goes in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleaned = isAnyLineOfToolThere(tool, shell, body) ? removeTheLine(tool, shell, body) : body;
    // ```
    let cleaned: String = if is_any_line_of_tool_there(tool, shell, body) {
        remove_the_line(tool, shell, body)
    } else {
        body.to_owned()
    };
    // What:
    // The line end that the body of the file uses.
    // Why:
    // A file of Windows keeps its line ends when a block is replaced or moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ending = lineEndingOf(body);
    // ```
    let ending: &str = line_ending_of(body);
    // What:
    // The comment and line of the tool, each ended the way the file ends its lines.
    // Why:
    // The block is one unit that goes in front of before-enter or at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = `${tool.comment}${ending}${line}${ending}`;
    // ```
    let block: String = format!("{}{ending}{line}{ending}", tool.comment);
    if let Some(offset) = before_enter_block_start(shell, &cleaned) {
        let before: &str = &cleaned[..offset];
        let after: &str = &cleaned[offset..];
        if before.is_empty() {
            return format!("{mark}{block}{after}");
        }
        return format!("{mark}{before}{ending}{block}{after}");
    }
    if cleaned.is_empty() {
        return format!("{mark}{block}");
    }
    return format!("{mark}{cleaned}{ending}{block}");
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // changing_a_start_file.unit.test.ts
/// ```
#[cfg(test)]
#[path = "changing_a_start_file_tests.rs"]
mod tests;

//! What:
//! Splits a typed line into the commands a rule can look at,
//! using the tree-sitter grammar of its shell.
//! Why:
//! Text in a here-document or a quoted string must not be treated as a command,
//! while commands inside substitutions,
//! loops and conditions must be.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function commandOccurrences(shell: Shell, line: string): CommandOccurrence[];
//! ```

/// What:
/// One piece of a parsed line,
/// such as a command or a word,
/// from the `tree_sitter` library.
/// Why:
/// Each command found is one of these,
/// and its start and end are what this file returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Node } from 'tree_sitter';
/// ```
use tree_sitter::Node;

/// What:
/// The thing that turns text into a tree of pieces,
/// from the `tree_sitter` library.
/// Why:
/// The typed line is read with the grammar of its shell,
/// so quoted text is never taken for a command.
use tree_sitter::Parser;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// There is one grammar for each shell,
/// and fish needs its own way to find where a command starts.
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that says whether a shell accepts a name for a variable.
/// Why:
/// fish's grammar does not mark `NAME=value` in front of a command,
/// so the part before `=` is checked here.
use crate::reading_shell_text::variable_assignments::is_variable_name;

/// What:
/// One command found in a typed line,
/// as byte ranges into that line.
/// Why:
/// Rules see only `start..end` (command name through arguments,
/// no redirection),
/// while environment insertion and unfinished-line filtering also need the raw command node range.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOccurrence {
    /// Byte offset of the command name,
    /// after any `NAME=value` in front.
    pub start: usize,
    /// Byte offset just after the last argument,
    /// before any redirection.
    pub end: usize,
    /// Byte offset of the raw command node,
    /// including leading assignments.
    pub raw_start: usize,
    /// Byte offset just after the raw command node,
    /// including redirections and heredoc markers.
    pub raw_end: usize,
    /// Whether this occurrence is the whole-line fallback used when the grammar found no command.
    pub from_fallback: bool,
}

/// What:
/// Finds every command in the line in source order.
/// Why:
/// A rule on commands looks at each of them;
/// when the grammar found none and the line is not blank,
/// the design says rules for commands see the whole line.
pub fn command_occurrences(
    shell: Shell,
    line: &str,
) -> Vec<CommandOccurrence> {
    let mut parser: Parser = Parser::new();
    let language = match shell {
        Shell::Bash => tree_sitter_bash::LANGUAGE.into(),
        Shell::Zsh => tree_sitter_zsh::LANGUAGE.into(),
        Shell::Fish => tree_sitter_fish::language(),
    };
    parser
        .set_language(&language)
        .expect("the bundled grammar must be accepted");
    let padded: String = if line.ends_with('\n') {
        line.to_string()
    } else {
        format!("{line}\n")
    };
    let Some(tree) = parser.parse(&padded, None) else {
        return fallback_occurrence(line);
    };
    let mut found: Vec<CommandOccurrence> = Vec::new();
    visit(tree.root_node(), shell, &padded, &mut found);
    found.sort_by_key(|occurrence| return (occurrence.start, occurrence.end));
    found.dedup();
    if found.is_empty() {
        return fallback_occurrence(line);
    }
    return found;
}

/// What:
/// The whole-line occurrence used when no command was found.
/// Why:
/// A broken or unfinished command still gets its rules,
/// while an empty line has nothing to check.
fn fallback_occurrence(line: &str) -> Vec<CommandOccurrence> {
    if line.trim().is_empty() {
        return Vec::new();
    }
    let length: usize = line.len();
    return vec![CommandOccurrence {
        start: 0,
        end: length,
        raw_start: 0,
        raw_end: length,
        from_fallback: true,
    }];
}

/// What:
/// Walks the syntax tree and extracts every `command` node,
/// including nested commands.
/// Why:
/// Tree-sitter puts commands inside substitutions,
/// loops and conditionals as ordinary child nodes.
fn visit(
    node: Node,
    shell: Shell,
    text: &str,
    found: &mut Vec<CommandOccurrence>,
) {
    if node.kind() == "command" {
        let extracted: Option<CommandOccurrence> = match shell {
            Shell::Fish => extract_fish_command(node, text),
            Shell::Bash | Shell::Zsh => extract_posix_command(node, text),
        };
        if let Some(occurrence) = extracted {
            found.push(occurrence);
        }
    }
    for index in 0..node.child_count() {
        if let Some(child) = node.child(index as u32) {
            visit(child, shell, text, found);
        }
    }
}

/// What:
/// Extracts one bash or zsh command:
/// its name field starts the text,
/// and redirections end it.
/// Why:
/// The grammar marks `variable_assignment` before the command name and `redirect` children separately.
fn extract_posix_command(
    node: Node,
    text: &str,
) -> Option<CommandOccurrence> {
    let name: Node = node.child_by_field_name("name")?;
    let start: usize = name.start_byte();
    let mut end: usize = name.end_byte();
    let mut first_redirect: Option<usize> = None;
    for index in 0..node.child_count() {
        let Some(child) = node.child(index as u32) else {
            continue;
        };
        let field: Option<&str> = node.field_name_for_child(index as u32);
        let is_redirect: bool = field == Some("redirect")
            || matches!(
                child.kind(),
                "file_redirect" | "herestring_redirect" | "heredoc_redirect"
            );
        if is_redirect && child.start_byte() >= start {
            first_redirect = Some(match first_redirect {
                Some(existing) => existing.min(child.start_byte()),
                None => child.start_byte(),
            });
            continue;
        }
        if field == Some("argument") && child.start_byte() >= start {
            end = end.max(child.end_byte());
        }
    }
    if let Some(redirect_start) = first_redirect
        && redirect_start > start
        && redirect_start < end
    {
        end = redirect_start;
    }
    if end < start {
        return None;
    }
    let _ = text;
    return Some(CommandOccurrence {
        start,
        end,
        raw_start: node.start_byte(),
        raw_end: node.end_byte(),
        from_fallback: false,
    });
}

/// What:
/// Extracts one fish command:
/// leading `NAME=value` words are stripped because fish does not mark them.
/// Why:
/// Fish gives the first word the name field even when it is an assignment,
/// so the real command name is the first word that is not an assignment.
fn extract_fish_command(
    node: Node,
    text: &str,
) -> Option<CommandOccurrence> {
    let mut words: Vec<(usize, Node)> = Vec::new();
    let mut redirect_starts: Vec<usize> = Vec::new();
    for index in 0..node.child_count() {
        let Some(child) = node.child(index as u32) else {
            continue;
        };
        let field: Option<&str> = node.field_name_for_child(index as u32);
        if field == Some("name") || field == Some("argument") {
            words.push((index as usize, child));
        } else if field == Some("redirect")
            || matches!(child.kind(), "file_redirect" | "stream_redirect")
        {
            redirect_starts.push(child.start_byte());
        }
    }
    words.sort_by_key(|(_, child)| return child.start_byte());
    let mut actual_start: Option<usize> = None;
    let mut actual_index: usize = 0;
    for (position, (_, child)) in words.iter().enumerate() {
        let raw: &str = &text[child.byte_range()];
        if actual_start.is_none() && is_fish_assignment_word(raw) {
            continue;
        }
        actual_start = Some(child.start_byte());
        actual_index = position;
        break;
    }
    let start: usize = actual_start?;
    let mut end: usize = words[actual_index].1.end_byte();
    let mut first_redirect: Option<usize> = None;
    for redirect_start in redirect_starts {
        if redirect_start >= start {
            first_redirect = Some(match first_redirect {
                Some(existing) => existing.min(redirect_start),
                None => redirect_start,
            });
        }
    }
    for (position, (_, child)) in words.iter().enumerate() {
        if position < actual_index {
            continue;
        }
        if let Some(redirect_start) = first_redirect
            && child.start_byte() >= redirect_start
        {
            continue;
        }
        end = end.max(child.end_byte());
    }
    if let Some(redirect_start) = first_redirect
        && redirect_start > start
        && redirect_start < end
    {
        end = redirect_start;
    }
    return Some(CommandOccurrence {
        start,
        end,
        raw_start: node.start_byte(),
        raw_end: node.end_byte(),
        from_fallback: false,
    });
}

/// What:
/// Whether a fish word starts with `NAME=`.
/// Why:
/// Fish has no assignment node;
/// the program removes these words itself before naming the command.
pub fn is_fish_assignment_word(raw: &str) -> bool {
    let Some(equals) = raw.find('=') else {
        return false;
    };
    return is_variable_name(&raw[..equals]);
}

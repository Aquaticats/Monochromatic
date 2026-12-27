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

/// Import one piece of a parsed text.
/// What:
/// `Node` is one piece in the tree that `tree_sitter` makes,
/// such as a command or a word.
/// It knows its kind,
/// its first and last byte,
/// and the pieces inside it.
/// Why:
/// Each command found is one of these,
/// and its start and end are what this file returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Node } from 'web-tree-sitter';
/// ```
use tree_sitter::Node;

/// Import the parser.
/// What:
/// `tree_sitter` was made for editors,
/// where a text is broken most of the time:
/// it always gives a tree,
/// and marks the parts it could not read.
/// It knows no language itself;
/// each language is a grammar of its own.
/// `Parser` holds one grammar and reads text with it.
/// Why:
/// A typed line is often unfinished or wrong,
/// and its commands still have to be found.
/// A pattern could not tell a command from the same words inside quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Parser } from 'web-tree-sitter';
/// ```
use tree_sitter::Parser;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// There is one grammar for each shell,
/// and fish needs its own way to find where a command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// A function that says whether a shell accepts a name for a variable.
/// Why:
/// fish's grammar does not mark `NAME=value` in front of a command,
/// so the part before `=` is checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isVariableName } from './variable_assignments.ts';
/// ```
use crate::reading_shell_text::variable_assignments::is_variable_name;

/// What:
/// The reader of a PowerShell line that finds its commands without a grammar.
/// Why:
/// PowerShell is no shell that tree-sitter reads here,
/// and its reader reports when it could not read the line safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scanPwshLine } from './pwsh_line_scanner.ts';
/// ```
use crate::reading_shell_text::pwsh_line_scanner::ScannedCommand;
use crate::reading_shell_text::pwsh_line_scanner::scan_pwsh_line;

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
    /// including redirections and the start of a here-document.
    pub raw_end: usize,
    /// Whether variables can be written in front of it.
    /// Words of the shell itself such as `export` do not take any,
    /// and a line without a command has no place for them.
    pub takes_variables: bool,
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
    if shell == Shell::Pwsh {
        let Some(scanned) = scan_pwsh_line(line) else {
            return Vec::new();
        };
        return pwsh_occurrences(scanned, line);
    }
    // What:
    // A new parser knows no language yet.
    // `mut` says that it will change,
    // which it does when it is given one.
    // Why:
    // The language is only known now,
    // from the shell the line was typed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parser = new Parser();
    // ```
    let mut parser: Parser = Parser::new();
    // What:
    // `into()` turns the form a grammar is published in into the one the parser takes.
    // The fish grammar is published in that form already,
    // as a function.
    // Why:
    // Each grammar comes from a project of its own,
    // and this is where they become the same thing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const language = { bash, zsh, fish }[shell];
    // ```
    let language = match shell {
        Shell::Bash => tree_sitter_bash::LANGUAGE.into(),
        Shell::Zsh => tree_sitter_zsh::LANGUAGE.into(),
        Shell::Fish => tree_sitter_fish::language(),
        // PowerShell is read before this match and never reaches a grammar here.
        Shell::Pwsh => tree_sitter_bash::LANGUAGE.into(),
    };
    parser
        .set_language(&language)
        // What:
        // `set_language` can fail,
        // and `expect` ends the program with this text if it does.
        // Why:
        // It fails only when a grammar is too old or too new for the parser,
        // which is settled when the program is built.
        // The tests of every shell would stop here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parser.setLanguage(language);
        // ```
        .expect("the bundled grammar must be accepted");
    // The grammars expect a line end behind the last word,
    // and the hook takes it off.
    let padded: String = if line.ends_with('\n') {
        line.to_string()
    } else {
        // What:
        // `format!` makes a text from a pattern;
        // `{line}` is replaced by the value of that name.
        // Why:
        // It adds the missing line end without touching the typed line itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${line}\n`;
        // ```
        format!("{line}\n")
    };
    // What:
    // `let Some(tree) = ... else` takes the tree out when there is one and runs the block when there is none.
    // Why:
    // Without a tree nothing is known about the line,
    // so the rules get to see all of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = parser.parse(padded);
    // if (tree === null) return fallbackOccurrence(line);
    // ```
    let Some(tree) = parser.parse(&padded, None) else {
        return fallback_occurrence(line);
    };
    let mut visited: Vec<CommandOccurrence> = Vec::new();
    // What:
    // `&padded` lends the text,
    // and `&mut visited` lends the list so that `visit` can add to it.
    // Why:
    // Commands sit at any depth of the tree,
    // so one list is passed down all the way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // visit(tree.rootNode, shell, padded, visited);
    // ```
    visit(tree.root_node(), shell, &padded, &mut visited);
    // What:
    // `into_iter` hands out the entries one by one,
    // `map` makes a new one of each,
    // and `..occurrence` copies the fields that are not named.
    // Why:
    // A command whose quote or bracket is still open reaches over the line end that was added here.
    // Nobody else knows about that one,
    // and cutting the typed line behind its end would end the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = visited
    //   .map((occurrence) => ({ ...occurrence, end: Math.min(occurrence.end, line.length) }))
    //   .filter((occurrence) => occurrence.start < occurrence.end);
    // ```
    let mut found: Vec<CommandOccurrence> = visited
        .into_iter()
        .map(|occurrence| {
            return CommandOccurrence {
                end: occurrence.end.min(line.len()),
                raw_end: occurrence.raw_end.min(line.len()),
                ..occurrence
            };
        })
        .filter(|occurrence| return occurrence.start < occurrence.end)
        .collect();
    // What:
    // `|occurrence| ...` is a small function without a name,
    // like an arrow function.
    // The pair it gives is compared by its first value and then by its second.
    // Why:
    // An outer command is met before the ones inside it,
    // and rules should see the line from left to right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // found.sort((a, b) => a.start - b.start || a.end - b.end);
    // ```
    found.sort_by_key(|occurrence| return (occurrence.start, occurrence.end));
    // `dedup` drops an entry that equals the one before it,
    // which needs the sorting.
    found.dedup();
    // A line that the grammar cannot make sense of still gets its rules.
    if found.is_empty() {
        return fallback_occurrence(line);
    }
    return found;
}

/// What:
/// Turns the commands of the PowerShell reader into the shape rules use.
/// Why:
/// The scanner has its own small record,
/// and a command that reaches past the typed line is cut off here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshOccurrences(scanned: ScannedCommand[], line: string): CommandOccurrence[]
/// ```
fn pwsh_occurrences(
    scanned: Vec<ScannedCommand>,
    line: &str,
) -> Vec<CommandOccurrence> {
    let mut found: Vec<CommandOccurrence> = Vec::new();
    for command in scanned {
        let start: usize = command.start.min(line.len());
        let end: usize = command.end.min(line.len());
        if start >= end {
            continue;
        }
        found.push(CommandOccurrence {
            start,
            end,
            raw_start: command.raw_start.min(line.len()),
            raw_end: command.raw_end.min(line.len()),
            takes_variables: command.takes_variables,
        });
    }
    found.sort_by_key(|occurrence| return (occurrence.start, occurrence.end));
    found.dedup();
    return found;
}

/// What:
/// Whether every rule may read this line without doubt.
/// Why:
/// A PowerShell line that the reader could not follow runs as typed,
/// with no rewrite and no hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lineIsReadSafely(shell: Shell, line: string): boolean
/// ```
pub fn line_is_read_safely(
    shell: Shell,
    line: &str,
) -> bool {
    if shell != Shell::Pwsh {
        return true;
    }
    return scan_pwsh_line(line).is_some();
}

/// What:
/// The whole-line occurrence used when no command was found.
/// Why:
/// A broken or unfinished command still gets its rules,
/// while an empty line has nothing to check.
fn fallback_occurrence(line: &str) -> Vec<CommandOccurrence> {
    // Enter on an empty line runs nothing,
    // so there is nothing to look at.
    if line.trim().is_empty() {
        return Vec::new();
    }
    let length: usize = line.len();
    // What:
    // `vec![...]` makes a list with these entries.
    // Why:
    // The whole line stands for its only command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ start: 0, end: length, rawStart: 0, rawEnd: length, takesVariables: false }];
    // ```
    return vec![CommandOccurrence {
        start: 0,
        end: length,
        raw_start: 0,
        raw_end: length,
        takes_variables: false,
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
    // What:
    // `match` on a pair looks at both values at once.
    // `|` between two names means either of them,
    // and `_` fits everything that is left.
    // Why:
    // Every grammar uses the name `command`.
    // fish needs the text as well,
    // because only the words themselves show which of them are variables.
    // bash and zsh have pieces of their own for `export`,
    // `unset` and their relatives,
    // which are commands to the person who types them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (node.kind === 'command') extracted = shell === 'fish' ? fishCommand(node, text) : posixCommand(node);
    // else if (node.kind === 'declaration_command' || node.kind === 'unset_command') extracted = wholePiece(node);
    // ```
    let extracted: Option<CommandOccurrence> = match (node.kind(), shell) {
        ("command", Shell::Fish) => extract_fish_command(node, text),
        ("command", Shell::Bash | Shell::Zsh) => extract_posix_command(node, text),
        ("declaration_command" | "unset_command", _) => Some(CommandOccurrence {
            start: node.start_byte(),
            end: node.end_byte(),
            raw_start: node.start_byte(),
            raw_end: node.end_byte(),
            takes_variables: false,
        }),
        _ => None,
    };
    // What:
    // `if let Some(...)` runs the block only when there is a value,
    // and gives it a name.
    // Why:
    // A command that consists of nothing but variables has no name and is left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (extracted !== undefined) found.push(extracted);
    // ```
    if let Some(occurrence) = extracted {
        found.push(occurrence);
    }
    // What:
    // `0..n` counts from 0 up to but not including `n`.
    // Why:
    // A command can hold further commands,
    // as in `echo $(date)`,
    // so the search goes on inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < node.childCount; index += 1) {
    // ```
    for index in 0..node.child_count() {
        // `as u32` converts the count,
        // because the library numbers the pieces with a smaller type.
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
    // What:
    // The `?` ends the function with `None` when there is no such piece.
    // Why:
    // Assignments in front are separate pieces here,
    // so the name is where the command itself starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = node.childForFieldName('name');
    // if (name === null) return undefined;
    // ```
    let name: Node = node.child_by_field_name("name")?;
    let start: usize = name.start_byte();
    // The end moves on with every argument that is found.
    let mut end: usize = name.end_byte();
    // Where the first redirection after the name starts,
    // once one was seen.
    let mut first_redirect: Option<usize> = None;
    for index in 0..node.child_count() {
        // The number comes from the count of the pieces,
        // so this never happens;
        // Rust still asks what to do then.
        let Some(child) = node.child(index as u32) else {
            continue;
        };
        // The role of this piece in the command,
        // such as `argument`,
        // when it has one.
        let field: Option<&str> = node.field_name_for_child(index as u32);
        // What:
        // `matches!` is true when the value is one of those listed;
        // `|` means "or".
        // Why:
        // The grammars of bash and zsh mark a redirection in different ways,
        // by its role or by its kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isRedirect = field === 'redirect' || redirectKinds.has(child.type);
        // ```
        let is_redirect: bool = field == Some("redirect")
            || matches!(
                child.kind(),
                "file_redirect" | "herestring_redirect" | "heredoc_redirect"
            );
        if is_redirect && child.start_byte() >= start {
            // What:
            // `match` takes the smaller of two positions when there already is one,
            // and the new one when there is not.
            // Why:
            // The pieces need not come in the order of the line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // firstRedirect = Math.min(firstRedirect ?? Infinity, child.startIndex);
            // ```
            first_redirect = Some(match first_redirect {
                Some(existing) => existing.min(child.start_byte()),
                None => child.start_byte(),
            });
            continue;
        }
        // A piece in front of the name is no argument of it.
        if field == Some("argument") && child.start_byte() >= start {
            end = end.max(child.end_byte());
        }
    }
    // In `echo a > file b` the argument `b` stands behind the redirection.
    // The command text then ends before it,
    // so a pattern never sees the file name.
    if let Some(redirect_start) = first_redirect
        && redirect_start > start
        && redirect_start < end
    {
        end = redirect_start;
    }
    if end < start {
        return None;
    }
    // The raw range also covers what stands in front of and behind the command text.
    return Some(CommandOccurrence {
        start,
        end,
        raw_start: node.start_byte(),
        raw_end: node.end_byte(),
        // `((1))` is arithmetic,
        // and only the grammar of zsh takes it for a command.
        takes_variables: !text[start..].starts_with("(("),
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
    // The name and the arguments together,
    // because fish calls `FOO=1` the name in `FOO=1 git push`.
    let mut words: Vec<Node> = Vec::new();
    // Where redirections start,
    // also those in front of the command.
    let mut redirect_starts: Vec<usize> = Vec::new();
    for index in 0..node.child_count() {
        let Some(child) = node.child(index as u32) else {
            continue;
        };
        let field: Option<&str> = node.field_name_for_child(index as u32);
        if field == Some("name") || field == Some("argument") {
            words.push(child);
        } else if field == Some("redirect")
            || matches!(child.kind(), "file_redirect" | "stream_redirect")
        {
            redirect_starts.push(child.start_byte());
        }
    }
    // The first word of the line has to be the first in the list.
    words.sort_by_key(|child| return child.start_byte());
    // Where the command itself starts,
    // once a word is found that is no variable.
    let mut actual_start: Option<usize> = None;
    let mut actual_index: usize = 0;
    // What:
    // `enumerate` gives each entry together with its position in the list.
    // Why:
    // The position is needed afterwards,
    // to go on from this word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, child] of words.entries()) {
    // ```
    for (position, child) in words.iter().enumerate() {
        let raw: &str = &text[child.byte_range()];
        // Only words in front of the command are variables;
        // in `dd if=disk` the second word is an argument.
        if actual_start.is_none() && is_fish_assignment_word(raw) {
            continue;
        }
        actual_start = Some(child.start_byte());
        actual_index = position;
        break;
    }
    // A line of nothing but variables has no command.
    let start: usize = actual_start?;
    let mut end: usize = words[actual_index].end_byte();
    let mut first_redirect: Option<usize> = None;
    // The first redirection behind the name is where the command text has to end.
    for redirect_start in redirect_starts {
        if redirect_start >= start {
            first_redirect = Some(match first_redirect {
                Some(existing) => existing.min(redirect_start),
                None => redirect_start,
            });
        }
    }
    // The end moves on to the last argument that stands before that redirection.
    for (position, child) in words.iter().enumerate() {
        if position < actual_index {
            continue;
        }
        // A redirection can also stand in the middle of the words,
        // and the text ends there.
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
        takes_variables: true,
    });
}

/// What:
/// Whether a fish word starts with `NAME=`.
/// Why:
/// Fish has no assignment node;
/// the program removes these words itself before naming the command.
pub fn is_fish_assignment_word(raw: &str) -> bool {
    // What:
    // `find` gives the position of the first `=`,
    // or `None`.
    // Why:
    // A word without one is no assignment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const equals = raw.indexOf('=');
    // if (equals === -1) return false;
    // ```
    let Some(equals) = raw.find('=') else {
        return false;
    };
    // `--color=auto` has an `=` too,
    // but what stands before it is no name.
    return is_variable_name(&raw[..equals]);
}

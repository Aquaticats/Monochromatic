//! What:
//! Names the parts of a typed bash command:
//! its command names,
//! options,
//! strings and so on.
//! Why:
//! bash prints what is typed in one color,
//! and the terminal recorder colors it in the finished recording.
//! This crate only says what each part is;
//! the recorder decides the colors and where they go.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// Turns a value into JSON.
/// Why:
/// The program prints the parts as JSON for the recorder.
use serde::Serialize;
/// What:
/// Reads source text into a syntax tree and finds the places a query names in it.
/// Why:
/// The bash grammar comes with a query that names commands,
/// options,
/// strings and so on.
use tree_sitter::{
    Parser,
    Query,
    QueryCursor,
    StreamingIterator,
};

/// What:
/// What a part of a command is.
/// The order is the order of strength:
/// where two parts cover the same character,
/// the later one names it.
/// Why:
/// The grammar names nested parts,
/// such as a variable inside a string,
/// and each character can have one color only.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartKind {
    /// `|`,
    /// `&&`,
    /// `>` and the like.
    Operator,
    /// The number of a file descriptor,
    /// such as the `2` in `2>&1`.
    FileDescriptor,
    /// A word that starts with `-`.
    Option,
    /// The name of a command.
    Command,
    /// A word of the shell itself,
    /// such as `if`.
    Keyword,
    /// Quoted text.
    String,
    /// The name of a variable.
    Variable,
    /// Text behind `#`.
    Comment,
}

/// What:
/// One part of a command,
/// from `start` up to but not including `end`,
/// counted in characters.
/// Why:
/// The recorder is written in TypeScript,
/// which does not count bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct CommandPart {
    /// Place of the first character.
    pub start: usize,
    /// Place behind the last character.
    pub end: usize,
    /// What the part is.
    pub kind: PartKind,
}

/// What:
/// Turns a name of the grammar's highlighting query into a kind,
/// or nothing for a name that is not colored.
/// Why:
/// The query is written for editors and names parts by what they usually look like there,
/// such as `constant` for an option.
fn kind_of_capture(name: &str) -> Option<PartKind> {
    return match name {
        "operator" => Some(PartKind::Operator),
        "number" => Some(PartKind::FileDescriptor),
        "constant" => Some(PartKind::Option),
        "function" => Some(PartKind::Command),
        "keyword" => Some(PartKind::Keyword),
        "string" => Some(PartKind::String),
        "property" => Some(PartKind::Variable),
        "comment" => Some(PartKind::Comment),
        _not_colored => None,
    };
}

/// What:
/// Returns the parts of one command,
/// from left to right and without overlap.
/// Text that is no part,
/// such as a plain argument,
/// is left out.
/// Why:
/// A recording shows each character once,
/// so each gets at most one kind.
///
/// # Panics
///
/// Panics when the bundled grammar or its query does not fit the parser,
/// which every test of this crate would show.
#[must_use]
pub fn parts_of_command(command: &str) -> Vec<CommandPart> {
    let language = tree_sitter_bash::LANGUAGE.into();
    let mut parser: Parser = Parser::new();
    parser
        .set_language(&language)
        .expect("the bundled grammar must be accepted");
    let query: Query = Query::new(&language, tree_sitter_bash::HIGHLIGHT_QUERY)
        .expect("the query of the bundled grammar must fit it");
    // The grammar expects a line end behind the last word.
    let line: String = format!("{command}\n");
    let Some(tree) = parser.parse(&line, None) else {
        return Vec::new();
    };
    // One kind for each byte, so that a stronger kind can replace a weaker one in place.
    let mut kind_of_byte: Vec<Option<PartKind>> = vec![None; line.len()];
    let mut cursor: QueryCursor = QueryCursor::new();
    let mut captures = cursor.captures(&query, tree.root_node(), line.as_bytes());
    while let Some((matched, index)) = captures.next() {
        let capture = matched.captures()[*index];
        let name: &str = query.capture_names()[capture.index as usize];
        let Some(kind) = kind_of_capture(name) else {
            continue;
        };
        for slot in &mut kind_of_byte[capture.node.byte_range()] {
            // `None` is weaker than every kind.
            *slot = (*slot).max(Some(kind));
        }
    }
    let mut parts: Vec<CommandPart> = Vec::new();
    for (place, (byte, _character)) in command.char_indices().enumerate() {
        let Some(kind) = kind_of_byte[byte] else {
            continue;
        };
        match parts.last_mut() {
            Some(last) if last.end == place && last.kind == kind => {
                last.end = place + 1;
            }
            _none_or_another => parts.push(CommandPart {
                start: place,
                end: place + 1,
                kind,
            }),
        }
    }
    return parts;
}

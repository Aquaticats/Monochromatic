//! What:
//! The plan's text with the request of one entry set to another request:
//! the byte span of that entry's `request` value,
//! the literal written in its place,
//! and every other byte of the file kept as it was.
//! Why:
//! People write this file,
//! and `update <tool id>@<version>` is the second command that writes it
//! (`install <tool>` appends entries and writes nothing else),
//! so a command that rewrote the file whole would lose the comments that say why each tool is there
//! and the layout they chose.
//! The repository's JSONC crate parses the text and reports where each value sits,
//! and this module splices the new request into exactly that place:
//! one JSON string literal,
//! so the neighbouring keys,
//! their comments and the file's own indentation stay byte for byte.
//! The work is one file per part,
//! named for what each holds:
//! the span of one entry's request value (`the_span_of_the_requests_value`),
//! and this file,
//! which writes the literal at that span.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // plan-request-rewrite.ts
//! export function planWithTheRequestOf(scope: 'repo' | 'global', source: string, label: string, requests: [string, string][]): string  // throws on a broken plan
//! ```

/// Where in a plan's text one entry's `request` value sits,
/// read from the parser's positions.
mod the_span_of_the_requests_value;

/// Imports the span type the parser reports,
/// which is a pair of byte offsets.
use monochromatic_jsonc_edit::JsoncSpan;

/// Imports the reader of one entry's request span.
use self::the_span_of_the_requests_value::the_span_of_the_requests_value;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `parse_plan` from `super::plan`,
/// which reads the text back before it is published.
use super::plan::parse_plan;
/// Imports `ScopeKind` from `super::scope`,
/// the scope whose plan the written text is read back as.
use super::scope::ScopeKind;

/// What:
/// The plan's text with the `request` of each `(tool id, request text)` pair set to that text,
/// and every other byte as it was.
/// Why:
/// This is the one write into a tool's declaration rather than into the file's end,
/// so it is checked before the caller publishes it:
/// the text it returns must parse,
/// and a request no entry holds refuses here rather than in the next command.
/// A pair whose text the entry already names changes nothing,
/// so a command that asks for the version a request already names writes no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planWithTheRequestOf(scope: 'repo' | 'global', source: string, label: string, requests: [string, string][]): string
/// ```
pub fn plan_with_the_request_of(
    scope: ScopeKind,
    source: &str,
    label: &str,
    requests: &[(String, String)],
) -> Result<String, ToolchainError> {
    if requests.is_empty() {
        return Ok(source.to_string());
    }
    // What: one `(start, end, literal)` per request whose text the plan does not already hold.
    // Why: the spans are the parser's byte offsets, and a request the entry already names needs no write at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edits: [number, number, string][] = [];
    // ```
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for (id, request) in requests {
        let span: JsoncSpan = the_span_of_the_requests_value(source, label, id)?;
        // What: the request as JSON writes it, quotes included, which is what replaces the old value.
        // Why: the value is a JSON string, and a version or an id may hold a character that has to be escaped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const literal = JSON.stringify(request);  // the quotes are part of it
        // ```
        let literal: String = match serde_json::to_string(request) {
            Ok(text) => text,
            Err(error) => {
                return Err(ToolchainError::config(format!(
                    "{label}: the request {request:?} for {id} cannot be written as JSON: {error}"
                )));
            }
        };
        // What: the value the file holds now, between the two offsets.
        // Why: a request the entry already names leaves the file alone, which is what keeps an update that
        //  changes nothing from rewriting a file people own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = source.slice(span.start.offset, span.end.offset);
        // if (current !== literal) edits.push([span.start.offset, span.end.offset, literal]);
        // ```
        let current: &str = &source[span.start.offset..span.end.offset];
        if current != literal {
            edits.push((span.start.offset, span.end.offset, literal));
        }
    }
    if edits.is_empty() {
        return Ok(source.to_string());
    }
    // What: the text with each literal written over its own span, from the last edit to the first.
    // Why: replacing from the end leaves every earlier offset naming the byte it was read at,
    //  which is the same order `plan_insert` splices in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = source;
    // for (const [start, end, literal] of edits.sort((a, b) => b[0] - a[0])) text = text.slice(0, start) + literal + text.slice(end);
    // ```
    let mut text: String = source.to_string();
    let mut ordered: Vec<(usize, usize, String)> = edits;
    ordered.sort_by_key(|(offset, _, _)| return std::cmp::Reverse(*offset));
    for (start, end, literal) in ordered {
        text.replace_range(start..end, &literal);
    }
    // What: the ids this write touched, for the refusal below.
    // Why: a text that would not read back must name what it was changing, or a person cannot tell which entry
    //  the parser objected to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ids = requests.map(([id]) => id).join(', ');
    // ```
    let mut ids: Vec<&str> = Vec::new();
    for (id, _) in requests {
        ids.push(id.as_str());
    }
    if let Err(error) = parse_plan(scope, &text, label) {
        return Err(ToolchainError::config(format!(
            "{label}: the request of {} cannot be written: {}",
            ids.join(", "),
            error.text()
        )));
    }
    return Ok(text);
}

/// The unit tests of rewriting one entry's request.
#[cfg(test)]
#[path = "plan_request_rewrite_tests.rs"]
mod tests;

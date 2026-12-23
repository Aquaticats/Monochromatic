//! What:
//!     Wrapping one logical line into lines that fit a width,
//!     keeping words and paths whole and detail columns aligned.
//! Why:
//!     Wrapping is the one place that decides line breaks,
//!     so every screen wraps tail text the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function wrapLine(line: Line, width: number): Line[]
//! ```

/// What:
///     `crate::screen::layout::{ Emphasis, Line, RowHang, Span, SpanKind }`
///     are the layout values wrapping splits and merges back.
/// Why:
///     Wrapping keeps each span's emphasis and follows a row's detail columns when present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, RowHang, Span, SpanKind } from './layout.ts';
/// ```
use super::{
    Emphasis,
    Line,
    RowHang,
    Span,
    SpanKind,
};
/// What:
///     `crate::screen::text::display_width` measures columns without counting terminal escapes.
/// Why:
///     Wrapping decisions and padding use display width,
///     so non-ASCII names still fit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth } from './text.ts';
/// ```
use crate::screen::text::display_width;

/// The fewest columns a row's detail column must leave before the detail moves to its own line.
const MIN_DETAIL_COLUMNS: usize = 20;

/// What:
///     `Atom` is one word,
///     one run of spaces or one unbreakable run during wrapping.
/// Why:
///     Wrapping moves whole words and whole paths to the next line without losing their emphasis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Atom = { text: string; emphasis: Emphasis; space: boolean; unbreakable: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct Atom {
    /// The sanitized text of this wrapping unit.
    text: String,
    /// Why this unit is emphasised.
    emphasis: Emphasis,
    /// Whether this unit is a run of spaces.
    space: bool,
    /// Whether this unit must stay whole.
    unbreakable: bool,
}

/// What:
///     `split_into_atoms` breaks a logical line into words,
///     space runs and unbreakable runs.
/// Why:
///     Wrapping breaks lines only at spaces,
///     so a word or path is never cut in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitIntoAtoms(line: Line): Atom[]
/// ```
fn split_into_atoms(line: &Line) -> Vec<Atom> {
    // An owned list starts empty; `Vec::new()` is its constructor.
    let mut atoms: Vec<Atom> = Vec::new();
    for span in &line.spans {
        if span.kind == SpanKind::Unbreakable {
            atoms.push(Atom {
                text: span.text.clone(),
                emphasis: span.emphasis,
                space: false,
                unbreakable: true,
            });
            continue;
        }
        // The current run of characters starts empty and has no space classification yet.
        let mut current: String = String::new();
        // `Option<bool>` is either "not started" or whether the run is spaces;
        // its sibling `bool` would not say the run has not begun.
        let mut current_is_space: Option<bool> = None;
        for character in span.text.chars() {
            let character_is_space: bool = character == ' ';
            // `match` handles the not-started case and a change from spaces to a word.
            match current_is_space {
                Some(previous) if previous == character_is_space => {
                    current.push(character);
                }
                Some(previous) => {
                    // `std::mem::take` moves the finished run out and leaves an empty String for the next run,
                    // without allocating a temporary replacement.
                    let finished: String = std::mem::take(&mut current);
                    atoms.push(Atom {
                        text: finished,
                        emphasis: span.emphasis,
                        space: previous,
                        unbreakable: false,
                    });
                    current.push(character);
                    current_is_space = Some(character_is_space);
                }
                None => {
                    current.push(character);
                    current_is_space = Some(character_is_space);
                }
            }
        }
        // `let Some` writes the final run when the span was not empty; `None` means nothing to flush.
        let Some(run_was_space) = current_is_space else {
            continue;
        };
        atoms.push(Atom {
            text: current,
            emphasis: span.emphasis,
            space: run_was_space,
            unbreakable: false,
        });
    }
    return atoms;
}

/// What:
///     `atoms_to_line` merges neighbouring atoms of one emphasis back into spans of one line.
/// Why:
///     One emphasised name prints with one style wrapper even after wrapping split its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function atomsToLine(atoms: Atom[]): Line
/// ```
fn atoms_to_line(atoms: Vec<Atom>) -> Line {
    let mut spans: Vec<Span> = Vec::new();
    for atom in atoms {
        // `last_mut()` lends the last span for appending; `Some` means one exists.
        let last: Option<&mut Span> = spans.last_mut();
        let Some(previous) = last else {
            spans.push(Span {
                text: atom.text,
                emphasis: atom.emphasis,
                kind: SpanKind::Text,
            });
            continue;
        };
        if previous.emphasis == atom.emphasis {
            previous.text.push_str(&atom.text);
            continue;
        }
        spans.push(Span {
            text: atom.text,
            emphasis: atom.emphasis,
            kind: SpanKind::Text,
        });
    }
    return Line::new(spans);
}

/// What:
///     `wrap_line` turns one logical line into one or more lines that fit `width`,
///     keeping unbreakable paths whole and preserving a line's leading indent on continuations.
/// Why:
///     Every screen line fits the terminal width,
///     except a path longer than the width,
///     which stays whole on its own line instead of being cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapLine(line: Line, width: number): Line[]
/// ```
pub(crate) fn wrap_line(
    line: &Line,
    width: usize,
) -> Vec<Line> {
    let plain_line: String = line.plain_text();
    if display_width(&plain_line) <= width {
        let fitting: Vec<Line> = Vec::from([line.clone()]);
        return fitting;
    }
    // `Option<&RowHang>` borrows the detail columns when this line is a row with detail.
    let hang: Option<&RowHang> = line.hang.as_ref();
    if let Some(columns) = hang {
        return wrap_hanging_line(line, width, columns);
    }
    if let Some(column) = line.continuation {
        return wrap_line_with_continuation(line, width, Some(column));
    }
    return wrap_line_with_continuation(line, width, None);
}

/// What:
///     `trim_trailing_spaces` removes unneeded right padding from a row head.
/// Why:
///     A detail moved to its own line leaves no reason to keep spaces before the line break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimTrailingSpaces(spans: Span[]): Span[]
/// ```
fn trim_trailing_spaces(spans: Vec<Span>) -> Vec<Span> {
    let mut trimmed: Vec<Span> = spans;
    while let Some(last) = trimmed.last_mut() {
        let without_spaces: &str = last.text.trim_end_matches(' ');
        if without_spaces.len() == last.text.len() {
            break;
        }
        last.text = without_spaces.to_string();
        if last.text.is_empty() {
            trimmed.pop();
        }
    }
    return trimmed;
}

/// What:
///     `wrap_hanging_line` wraps a row so detail continues under its own column,
///     or moves the whole detail to its own indented line when the column leaves too few columns.
/// Why:
///     A wrapped detail must stay aligned under the detail column it started in,
///     and narrow windows read better with the detail below its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapHangingLine(line: Line, width: number, hang: RowHang): Line[]
/// ```
fn wrap_hanging_line(
    line: &Line,
    width: usize,
    hang: &RowHang,
) -> Vec<Line> {
    let detail_index: usize = hang.detail_span.min(line.spans.len());
    let head_spans: Vec<Span> = line.spans[..detail_index].to_vec();
    let detail_spans: Vec<Span> = line.spans[detail_index..].to_vec();
    if detail_spans.is_empty() {
        return wrap_line_with_continuation(line, width, None);
    }
    let detail_room: usize = width.saturating_sub(hang.column);
    if hang.column < width && detail_room >= MIN_DETAIL_COLUMNS {
        return wrap_line_with_continuation(line, width, Some(hang.column));
    }
    let mut output: Vec<Line> = Vec::new();
    let trimmed_head: Vec<Span> = trim_trailing_spaces(head_spans);
    if !trimmed_head.is_empty() {
        let head_line: Line = Line::new(trimmed_head);
        for head_part in wrap_line_with_continuation(&head_line, width, None) {
            output.push(head_part);
        }
    }
    let mut own_spans: Vec<Span> = Vec::new();
    if hang.indent > 0 {
        let indent_text: String = " ".repeat(hang.indent);
        own_spans.push(Span::plain(&indent_text));
    }
    for span in detail_spans {
        own_spans.push(span);
    }
    let own_line: Line = Line::new(own_spans);
    for detail_part in wrap_line_with_continuation(&own_line, width, Some(hang.indent)) {
        output.push(detail_part);
    }
    return output;
}

/// What:
///     `wrap_line_with_continuation` wraps atoms at spaces,
///     using an optional fixed column for continuation lines.
/// Why:
///     Prose keeps its own leading indent,
///     while a hanging row detail starts every continuation under its detail column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapLineWithContinuation(line: Line, width: number, continuation: number | undefined): Line[]
/// ```
fn wrap_line_with_continuation(
    line: &Line,
    width: usize,
    continuation: Option<usize>,
) -> Vec<Line> {
    let atoms: Vec<Atom> = split_into_atoms(line);
    let mut wrapped: Vec<Line> = Vec::new();
    let mut current_atoms: Vec<Atom> = Vec::new();
    let mut indent_atoms: Vec<Atom> = Vec::new();
    let mut pending_spaces: Vec<Atom> = Vec::new();
    let mut current_width: usize = 0;
    let mut indent_width: usize = 0;
    let mut has_word: bool = false;
    for atom in atoms {
        let atom_width: usize = display_width(&atom.text);
        if atom.space {
            if !has_word {
                indent_atoms.push(atom.clone());
                current_atoms.push(atom);
                current_width += atom_width;
                indent_width += atom_width;
            } else {
                pending_spaces.push(atom);
            }
            continue;
        }
        let mut spaces_width: usize = 0;
        for space_atom in &pending_spaces {
            spaces_width += display_width(&space_atom.text);
        }
        if has_word && current_width + spaces_width + atom_width > width {
            // The pending spaces are dropped at the break, and the next line starts at its continuation column.
            wrapped.push(atoms_to_line(current_atoms));
            // `match` chooses between a fixed hanging column and the first line's own indent.
            current_atoms = match continuation {
                Some(column) => {
                    let spaces: String = " ".repeat(column);
                    Vec::from([Atom {
                        text: spaces,
                        emphasis: Emphasis::Plain,
                        space: true,
                        unbreakable: false,
                    }])
                }
                None => indent_atoms.clone(),
            };
            current_width = match continuation {
                Some(column) => column,
                None => indent_width,
            };
            pending_spaces.clear();
        }
        // `drain(..)` moves each pending space into the finished line in order.
        for space_atom in pending_spaces.drain(..) {
            current_width += display_width(&space_atom.text);
            current_atoms.push(space_atom);
        }
        current_width += atom_width;
        current_atoms.push(atom);
        has_word = true;
    }
    // Trailing spaces at the end of a line, such as a question prompt's space, are kept.
    for space_atom in pending_spaces.drain(..) {
        current_atoms.push(space_atom);
    }
    if !current_atoms.is_empty() {
        wrapped.push(atoms_to_line(current_atoms));
    }
    if wrapped.is_empty() {
        wrapped.push(Line::empty());
    }
    return wrapped;
}

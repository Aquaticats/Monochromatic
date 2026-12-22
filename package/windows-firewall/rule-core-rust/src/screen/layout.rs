//! What:
//!     Lines made of emphasised text spans,
//!     wrapped to a terminal width,
//!     and coloured only at the very end.
//! Why:
//!     Emphasis states meaning such as a name,
//!     a command to type,
//!     done or a warning,
//!     so the same screen prints plain text without colour and colour adds weight and colour alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Emphasis = 'plain' | 'heading' | 'name' | 'command' | 'done' | 'warning';
//! export class Line { spans: Span[]; }
//! export class RenderOptions { width: number; color: boolean; }
//! ```

/// What:
///     `crate::screen::text::{ display_width, sanitize_external }` measure columns
///     and make text from other programs safe for one line.
/// Why:
///     Wrapping and padding measure columns,
///     and every span cleans any control character before it can reach a screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    display_width,
    sanitize_external,
};

/// What:
///     `MIN_SCREEN_WIDTH` and `MAX_SCREEN_WIDTH` are the narrowest and widest columns a screen is laid out for.
/// Why:
///     The accepted screens fit between these bounds and the caller's terminal width is clamped into them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_SCREEN_WIDTH = 60;
/// const MAX_SCREEN_WIDTH = 90;
/// ```
pub const MIN_SCREEN_WIDTH: usize = 60;
/// The widest column count a screen may use.
pub const MAX_SCREEN_WIDTH: usize = 90;

/// What:
///     `ANSI_BOLD`,
///     `ANSI_COMMAND`,
///     `ANSI_DONE`,
///     `ANSI_WARNING` and `ANSI_RESET` are the only escape sequences a coloured screen writes.
/// Why:
///     All colour and weight is added at the final render step,
///     after every word and emphasis meaning is settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSI_BOLD = '\x1b[1m';
/// const ANSI_COMMAND = '\x1b[1;36m';
/// const ANSI_DONE = '\x1b[1;32m';
/// const ANSI_WARNING = '\x1b[1;33m';
/// const ANSI_RESET = '\x1b[0m';
/// ```
const ANSI_BOLD: &str = "\u{1b}[1m";
/// Bold cyan for something the person can type.
const ANSI_COMMAND: &str = "\u{1b}[1;36m";
/// Bold green for a completed change.
const ANSI_DONE: &str = "\u{1b}[1;32m";
/// Bold yellow for a warning.
const ANSI_WARNING: &str = "\u{1b}[1;33m";
/// The reset that returns the terminal to its plain style.
const ANSI_RESET: &str = "\u{1b}[0m";

/// What:
///     `Emphasis` says why a run of text is emphasised:
///     a heading,
///     a name,
///     a command to type,
///     something done,
///     or a warning.
///     Its sibling is a bare colour,
///     which would lose the meaning when colour is off.
/// Why:
///     A plain screen still reads correctly because the wording and weight carry the meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Emphasis = 'plain' | 'heading' | 'name' | 'command' | 'done' | 'warning';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Emphasis {
    /// Ordinary text with no added weight or colour.
    Plain,
    /// A heading that names the section a person is reading.
    Heading,
    /// A program or product name.
    Name,
    /// A command the person can type.
    Command,
    /// The word `Done` after a change succeeded.
    Done,
    /// A warning about what may go wrong.
    Warning,
}

/// What:
///     `SpanKind` says whether a run of text may be split at spaces when a line wraps.
///     Its sibling is text broken into words,
///     which keeps its emphasis but lets words move to the next line.
/// Why:
///     A path is never cut,
///     so a path span moves whole onto its own line instead of splitting at a space or a separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpanKind = 'text' | 'unbreakable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanKind {
    /// Text that wraps at spaces like ordinary prose.
    Text,
    /// Text such as a path that stays whole on one line.
    Unbreakable,
}

/// What:
///     `Span` is one run of text with one emphasis meaning and how it may wrap.
/// Why:
///     Every screen line is built from spans,
///     so the same plain words carry their meaning until the final colour step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Span = { text: string; emphasis: Emphasis; kind: SpanKind };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Span {
    /// The sanitized text of this run.
    pub text: String,
    /// Why this run is emphasised.
    pub emphasis: Emphasis,
    /// Whether wrapping may split this run at spaces.
    pub kind: SpanKind,
}

/// Building spans with external text already made safe.
impl Span {
    /// What:
    ///     `Span::plain` makes an unemphasised span and escapes any control character in its text.
    /// Why:
    ///     Most screen text is plain prose,
    ///     and sanitizing here keeps a hostile name from faking a line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static plain(text: string): Span
    /// ```
    pub fn plain(text: &str) -> Self {
        // `sanitize_external` returns an owned String, and `SpanKind::Text` lets the words wrap.
        return Self {
            text: sanitize_external(text),
            emphasis: Emphasis::Plain,
            kind: SpanKind::Text,
        };
    }

    /// What:
    ///     `Span::styled` makes one emphasised span and escapes any control character in its text.
    /// Why:
    ///     Names,
    ///     commands,
    ///     done words and warnings carry their meaning as a span kind before colour is added.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static styled(text: string, emphasis: Emphasis): Span
    /// ```
    pub fn styled(
        text: &str,
        emphasis: Emphasis,
    ) -> Self {
        return Self {
            text: sanitize_external(text),
            emphasis,
            kind: SpanKind::Text,
        };
    }

    /// What:
    ///     `Span::unbreakable` makes a plain span that wrapping keeps whole,
    ///     for a path or another token that must not be cut.
    /// Why:
    ///     A path stays whole on its own line when it does not fit the remaining columns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static unbreakable(text: string): Span
    /// ```
    pub fn unbreakable(text: &str) -> Self {
        return Self {
            text: sanitize_external(text),
            emphasis: Emphasis::Plain,
            kind: SpanKind::Unbreakable,
        };
    }
}

/// What:
///     `Line` is one logical screen line made of emphasised spans before wrapping and colour.
/// Why:
///     A screen is a list of lines plus an optional question,
///     and wrapping happens at render time when the terminal width is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Line { spans: Span[]; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Line {
    /// The runs of text in this line,
    /// in reading order.
    pub spans: Vec<Span>,
}

/// Building and inspecting logical lines.
impl Line {
    /// What:
    ///     `Line::new` wraps spans into one logical line.
    /// Why:
    ///     Screen builders spell a line as the spans that carry its emphasis.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(spans: Span[]): Line
    /// ```
    pub fn new(spans: Vec<Span>) -> Self {
        return Self {
            spans,
        };
    }

    /// What:
    ///     `Line::plain` makes a logical line of one plain span.
    /// Why:
    ///     Prose lines with no emphasis still go through the same sanitizing and wrapping path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static plain(text: string): Line
    /// ```
    pub fn plain(text: &str) -> Self {
        let spans: Vec<Span> = Vec::from([Span::plain(text)]);
        return Self {
            spans,
        };
    }

    /// What:
    ///     `Line::empty` makes a line with no spans,
    ///     which renders as a blank line.
    /// Why:
    ///     Accepted screens separate groups of lines with blank lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static empty(): Line
    /// ```
    pub fn empty() -> Self {
        return Self {
            spans: Vec::new(),
        };
    }

    /// What:
    ///     `Line::push` appends one span to this line.
    /// Why:
    ///     Screen builders add a plain lead then an emphasised name or command to the same line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// push(span: Span): void
    /// ```
    pub fn push(
        &mut self,
        span: Span,
    ) {
        self.spans.push(span);
    }

    /// What:
    ///     `Line::plain_text` joins every span's sanitized text without style or spacing changes.
    /// Why:
    ///     Wrapping measures the plain text of a line and tests compare displayed words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plainText(): string
    /// ```
    pub fn plain_text(&self) -> String {
        // `String::new()` starts an owned text buffer; `String` owns its bytes where `&str` borrows.
        let mut text: String = String::new();
        for span in &self.spans {
            // `&span` borrows each span read-only; its text is copied into the line buffer.
            text.push_str(&span.text);
        }
        return text;
    }
}

/// What:
///     `RenderOptions` is what the terminal tells the screen renderer:
///     how many columns it has and whether it shows colour.
///     Its sibling is hard-coded width or colour,
///     which would make tests and narrow terminals disagree with the real output.
/// Why:
///     Width and colour are passed in at the very end,
///     so the same screen renders plain or coloured and fits the given width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RenderOptions {
///   constructor(readonly width: number, readonly color: boolean) {}
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RenderOptions {
    /// The terminal width in columns,
    /// clamped between `MIN_SCREEN_WIDTH` and `MAX_SCREEN_WIDTH`.
    pub width: usize,
    /// Whether the final text adds ANSI colour and weight.
    pub color: bool,
}

/// Building terminal options within the supported width range.
impl RenderOptions {
    /// What:
    ///     `RenderOptions::new` clamps `width` between the narrowest and widest screen
    ///     and records whether colour is on.
    /// Why:
    ///     A caller reads the terminal width once,
    ///     and screens promise at least 60 and at most 90 columns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(width: number, color: boolean): RenderOptions
    /// ```
    pub fn new(
        width: usize,
        color: bool,
    ) -> Self {
        // `.clamp` keeps the width inside the named bounds instead of trusting the terminal.
        let clamped: usize = width.clamp(MIN_SCREEN_WIDTH, MAX_SCREEN_WIDTH);
        return Self {
            width: clamped,
            color,
        };
    }

    /// What:
    ///     `RenderOptions::plain` makes plain-text options at one width.
    /// Why:
    ///     Tests and pipes that do not show colour use the same layout with no escape sequences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static plain(width: number): RenderOptions
    /// ```
    pub fn plain(width: usize) -> Self {
        return Self::new(width, false);
    }

    /// What:
    ///     `RenderOptions::colored` makes options with ANSI colour and weight at one width.
    /// Why:
    ///     An interactive terminal shows the same screen with emphasis painted at the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static colored(width: number): RenderOptions
    /// ```
    pub fn colored(width: usize) -> Self {
        return Self::new(width, true);
    }
}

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
            // The pending spaces are dropped at the break, and the next line starts with the same indent.
            wrapped.push(atoms_to_line(current_atoms));
            current_atoms = indent_atoms.clone();
            current_width = indent_width;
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

/// What:
///     `ansi_prefix` returns the escape sequence that carries one emphasis meaning,
///     or nothing for plain text.
/// Why:
///     The final renderer maps meaning to weight and colour in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ansiPrefix(emphasis: Emphasis): string | undefined
/// ```
fn ansi_prefix(emphasis: Emphasis) -> Option<&'static str> {
    // `match` maps every emphasis kind to its escape or plain text.
    match emphasis {
        Emphasis::Plain => return None,
        Emphasis::Heading | Emphasis::Name => return Some(ANSI_BOLD),
        Emphasis::Command => return Some(ANSI_COMMAND),
        Emphasis::Done => return Some(ANSI_DONE),
        Emphasis::Warning => return Some(ANSI_WARNING),
    }
}

/// What:
///     `format_spans` joins one wrapped line's spans,
///     adding ANSI weight and colour only when `color` is true.
/// Why:
///     The same logical line prints plain for pipes and tests and coloured for a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatSpans(spans: Span[], color: boolean): string
/// ```
fn format_spans(
    spans: &[Span],
    color: bool,
) -> String {
    let mut output: String = String::new();
    for span in spans {
        if !color {
            output.push_str(&span.text);
            continue;
        }
        // `Option<&str>` is either an escape prefix or no style for plain text.
        let prefix: Option<&'static str> = ansi_prefix(span.emphasis);
        let Some(code) = prefix else {
            output.push_str(&span.text);
            continue;
        };
        output.push_str(code);
        output.push_str(&span.text);
        output.push_str(ANSI_RESET);
    }
    return output;
}

/// What:
///     `render_line` wraps one logical line to the options' width and formats every wrapped line.
/// Why:
///     Screen rendering and tests both need the same wrapped,
///     optionally coloured lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderLine(line: Line, options: RenderOptions): string[]
/// ```
pub(crate) fn render_line(
    line: &Line,
    options: RenderOptions,
) -> Vec<String> {
    let width: usize = options.width.clamp(MIN_SCREEN_WIDTH, MAX_SCREEN_WIDTH);
    let wrapped: Vec<Line> = wrap_line(line, width);
    let mut rendered: Vec<String> = Vec::new();
    for wrapped_line in &wrapped {
        rendered.push(format_spans(&wrapped_line.spans, options.color));
    }
    return rendered;
}

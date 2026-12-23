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
///     `mod wrap` declares the sibling file holding the line-breaking logic:
///     it breaks lines at spaces and keeps unbreakable paths whole.
/// Why:
///     Wrapping is its own file so the layout module stays within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as wrap from './wrap.ts';
/// ```
mod wrap;

/// What:
///     `crate::screen::text::display_width` counts the terminal columns a piece of text uses,
///     counting wide characters as two and ignoring colour escape codes.
/// Why:
///     Wrapping and column alignment measure text by displayed width,
///     not by bytes or characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth } from './text.ts';
/// ```
use crate::screen::text::display_width;
/// What:
///     `crate::screen::text::sanitize_external` escapes control characters in text
///     that came from outside this program.
/// Why:
///     Every span strips control characters out of its text before the line can reach a terminal,
///     so an outside name cannot redraw the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;

/// What:
///     `MIN_SCREEN_WIDTH` and `MAX_SCREEN_WIDTH` are the narrowest and widest columns a screen is laid out for.
/// Why:
///     The accepted screens fit between these bounds and the caller's terminal width is clamped into them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_SCREEN_WIDTH = 40;
/// const MAX_SCREEN_WIDTH = 90;
/// ```
pub const MIN_SCREEN_WIDTH: usize = 40;
/// The widest column count a screen may use.
pub const MAX_SCREEN_WIDTH: usize = 90;
/// What:
///     `RowHang` marks where a row's detail span starts and how a moved detail line is indented.
/// Why:
///     Wrapped detail continues under its own column,
///     and a narrow window moves the whole detail below its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowHang = { detailSpan: number; column: number; indent: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RowHang {
    /// Index of the first detail span;
    /// spans before it form the row head.
    pub(crate) detail_span: usize,
    /// First display column of the detail when it shares the row line.
    pub(crate) column: usize,
    /// Leading spaces on a detail line moved below the row.
    pub(crate) indent: usize,
}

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
    /// Where this row's detail column starts,
    /// when this line is a row with a detail column.
    pub(crate) hang: Option<RowHang>,
    /// Column continuation lines start at,
    /// when this line wraps prose under its own text.
    pub(crate) continuation: Option<usize>,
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
            hang: None,
            continuation: None,
        };
    }

    /// What:
    ///     `Line::with_detail_hang` marks the first detail span and the columns its wrapping follows.
    /// Why:
    ///     A row's detail wraps under its own column,
    ///     or moves whole to its own indented line when that column is too close to the edge.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withDetailHang(detailSpan: number, column: number, indent: number): Line
    /// ```
    pub(crate) fn with_detail_hang(
        mut self,
        detail_span: usize,
        column: usize,
        indent: usize,
    ) -> Self {
        self.hang = Some(RowHang {
            detail_span,
            column,
            indent,
        });
        return self;
    }

    /// What:
    ///     `Line::with_continuation` makes wrapped continuation lines start at one column.
    /// Why:
    ///     Doctor check lines and list rows wrap under the text they belong to.
    pub fn with_continuation(
        mut self,
        column: usize,
    ) -> Self {
        self.continuation = Some(column);
        return self;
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
            hang: None,
            continuation: None,
        };
    }

    /// What:
    ///     `Line::indented` makes a plain line that starts two columns in.
    /// Why:
    ///     Every sentence of a screen stands under the same margin,
    ///     apart from what the person types.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static indented(text: string): Line { return Line.plain(`  ${text}`); }
    /// ```
    pub fn indented(text: &str) -> Self {
        return Self::plain(&format!("  {text}"));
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
            hang: None,
            continuation: None,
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
    /// Whether long paths may break at a backslash on a terminal.
    pub break_paths: bool,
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
            break_paths: false,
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

    /// What:
    ///     `with_path_breaks` sets whether long paths break at backslashes.
    /// Why:
    ///     Only a terminal wraps paths at backslashes;
    ///     pipes keep them whole.
    pub fn with_path_breaks(
        mut self,
        break_paths: bool,
    ) -> Self {
        self.break_paths = break_paths;
        return self;
    }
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
    let mut rendered: Vec<String> = Vec::new();
    // A long path on a terminal breaks at a backslash with its continuation under its start.
    if options.break_paths
        && let Some(parts) = break_long_path_line(line, width)
    {
        for part in &parts {
            rendered.push(format_spans(&part.spans, options.color));
        }
        return rendered;
    }
    let wrapped: Vec<Line> = wrap::wrap_line(line, width);
    for wrapped_line in &wrapped {
        rendered.push(format_spans(&wrapped_line.spans, options.color));
    }
    return rendered;
}

/// What:
///     `break_long_path_line` breaks a line whose last span is a long path at backslashes.
/// Why:
///     A console would break a long path in the middle of a name;
///     breaking at backslashes keeps each folder name whole and indents the rest under the start.
fn break_long_path_line(
    line: &Line,
    width: usize,
) -> Option<Vec<Line>> {
    if display_width(&line.plain_text()) <= width {
        return None;
    }
    let last: &Span = line.spans.last()?;
    if last.kind != SpanKind::Unbreakable || !last.text.contains('\\') {
        return None;
    }
    let prefix_width: usize = line.spans[..line.spans.len() - 1]
        .iter()
        .map(|span| return display_width(&span.text))
        .sum();
    if prefix_width >= width {
        return None;
    }
    let max_text: usize = width - prefix_width;
    let mut chunks: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut current_width: usize = 0;
    let path: &str = last.text.as_str();
    let mut start: usize = 0;
    for (index, character) in path.char_indices() {
        if character != '\\' {
            continue;
        }
        let end: usize = index + 1;
        let piece: &str = &path[start..end];
        let piece_width: usize = display_width(piece);
        if current_width > 0 && current_width + piece_width > max_text {
            chunks.push(std::mem::take(&mut current));
            current_width = 0;
        }
        current.push_str(piece);
        current_width += piece_width;
        start = end;
    }
    if start < path.len() {
        let piece: &str = &path[start..];
        let piece_width: usize = display_width(piece);
        if current_width > 0 && current_width + piece_width > max_text {
            chunks.push(std::mem::take(&mut current));
        }
        current.push_str(piece);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    if chunks.len() <= 1 {
        return None;
    }
    let indent: String = " ".repeat(prefix_width);
    let mut lines: Vec<Line> = Vec::new();
    for (position, chunk) in chunks.iter().enumerate() {
        let mut spans: Vec<Span> = Vec::new();
        if position == 0 {
            spans.extend(line.spans[..line.spans.len() - 1].iter().cloned());
        } else {
            spans.push(Span::plain(&indent));
        }
        spans.push(Span::unbreakable(chunk.as_str()));
        lines.push(Line::new(spans));
    }
    return Some(lines);
}

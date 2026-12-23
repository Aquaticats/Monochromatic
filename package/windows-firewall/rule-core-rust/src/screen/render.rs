//! What:
//!     Building and rendering one `Screen` value into its final text.
//! Why:
//!     Every screen prints through this one function,
//!     and it lives in its own file under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function renderScreen(screen: Screen, options: RenderOptions): string
//! ```

/// What:
///     `crate::screen::Screen` is the screen value this file builds and renders.
/// Why:
///     The inherent methods belong to the screen type declared beside this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ self, RenderOptions }` wraps and styles each line.
/// Why:
///     Rendering turns logical lines into terminal-width text and colour spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderLine, RenderOptions } from './layout.ts';
/// ```
use crate::screen::layout::{
    self,
    RenderOptions,
};
/// What:
///     `crate::screen::question::Question` is the optional question at the end of a screen.
/// Why:
///     The question prompt is rendered as the last line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './question.ts';
/// ```
use crate::screen::question::Question;

/// Building and rendering one screen.
impl Screen {
    /// What:
    ///     `Screen::new` wraps lines and an optional question into one screen.
    /// Why:
    ///     A screen always has the same shape:
    ///     lines plus,
    ///     where it asks,
    ///     the question at the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(lines: Line[], question?: Question): Screen
    /// ```
    pub fn new(
        lines: Vec<crate::screen::Line>,
        question: Option<Question>,
    ) -> Self {
        // What: `Self { ... }` builds `Screen` without naming the type again;
        //       `Option<Question>` is Rust's "value or nothing" wrapper.
        // Why: The two fields arrive from the caller and are stored as given.
        return Self {
            lines,
            question,
        };
    }

    /// What:
    ///     `Screen::render` lays this screen out at the options' width and colour and returns its whole text.
    /// Why:
    ///     A test compares one rendered screen with the accepted text,
    ///     and the command loop prints the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// render(options: RenderOptions): string { return renderScreen(this, options); }
    /// ```
    pub fn render(
        &self,
        options: RenderOptions,
    ) -> String {
        return render_screen(self, options);
    }
}

/// What:
///     `render_screen` wraps every line and the question prompt to the width,
///     colours emphasis runs only when colour is on,
///     and joins the lines with newlines and a final newline.
/// Why:
///     This is the very end where emphasis becomes weight and colour,
///     so the same screen comes out plain without colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderScreen(screen: Screen, options: RenderOptions): string {
///   const lines = [...screen.lines, ...(screen.question ? [screen.question.prompt] : [])];
///   return lines.flatMap((line) => renderLine(line, options)).join('\n') + '\n';
/// }
/// ```
pub fn render_screen(
    screen: &Screen,
    options: RenderOptions,
) -> String {
    // What: `Vec::new()` starts an empty owned list of rendered text lines;
    //       `Vec<String>` is growable where `&[String]` would borrow and `[String; N]` has fixed length.
    // Why: Wrapping one logical line may produce several output lines to push.
    let mut rendered_lines: Vec<String> = Vec::new();
    // `&screen.lines` borrows the screen's lines read-only without copying them.
    for line in &screen.lines {
        for wrapped in layout::render_line(line, options) {
            rendered_lines.push(wrapped);
        }
    }
    // `Option<Question>` is either the question at the end or nothing; `Some` borrows it read-only.
    let question: Option<&Question> = screen.question.as_ref();
    if let Some(ending) = question {
        for wrapped in layout::render_line(&ending.prompt, options) {
            rendered_lines.push(wrapped);
        }
    }
    if rendered_lines.is_empty() {
        // `String::new()` is the empty owned text, so an empty screen renders as nothing.
        return String::new();
    }
    let mut output: String = String::new();
    for (position, rendered_line) in rendered_lines.iter().enumerate() {
        if position > 0 {
            output.push('\n');
        }
        output.push_str(rendered_line);
    }
    output.push('\n');
    return output;
}

//! What:
//!     Formats one place of a repeat list as the two lines people read:
//!     `path:line` with the innermost heading,
//!     then an indented quoted statement shortened like the report's text.
//! Why:
//!     Check and report show a place the same way,
//!     so both can call this one formatter instead of repeating its layout and short cut.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shownPlace.ts
//! // shownPlaceLines(place): [string, string]
//! // statementLine(placeText, paragraphFirstLines, fallbackLine, statement): number
//! ```

/// Import the report text cut helper.
/// What:
///     `shorten_place_text` cuts a text to the report's readable length without splitting a character;
///     its sibling `REPORT_PASSAGE_TEXT_CHARS` is that cut length.
/// Why:
///     The brief says a check shortens its statement as today,
///     and that is the report's own short cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortenPlaceText } from './reportFormat.ts';
/// ```
use crate::report_format::shorten_place_text;

/// What:
///     One place prepared for the two plain-text lines of a repeat list.
/// Why:
///     The formatter needs only the path,
///     paragraph line,
///     heading titles and repeated statement,
///     so check and report can both build it from their own place records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownPlace = { path: string; line: number; titles: string; statement: string };
/// ```
pub(crate) struct ShownPlace<'a> {
    /// Repository-relative path of the Markdown file that holds the place.
    pub(crate) path: &'a str,
    /// Inclusive 1-based source line of the paragraph the statement stands in.
    pub(crate) line: usize,
    /// Heading titles from the outermost heading down to the place's own heading.
    pub(crate) titles: &'a str,
    /// The statement the other place repeats most clearly.
    pub(crate) statement: &'a str,
}

/// What:
///     Returns the last heading title of a place's joined title path.
/// Why:
///     A repeat list names the place by its innermost heading,
///     while a JSON record keeps the whole title path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function innermostHeading(titles: string): string {
///   const parts = titles.split(' > ');
///   return parts[parts.length - 1];
/// }
/// ```
pub(crate) fn innermost_heading(titles: &str) -> &str {
    // `rsplit_once` splits at the last ` > ` separator and returns the part after it.
    let Some((_, innermost)) = titles.rsplit_once(" > ") else {
        return titles;
    };
    // `innermost` borrows the last heading title without copying it.
    return innermost;
}

/// What:
///     Finds the source line of the paragraph that holds one statement.
/// Why:
///     A place can hold several paragraphs,
///     and the printed line must point at the paragraph the shown statement stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statementLine(placeText: string, paragraphFirstLines: number[], fallbackLine: number, statement: string): number {
///   const paragraphs = placeText.split('\n');
///   for (let i = 0; i < paragraphs.length; i++) {
///     if (paragraphs[i].includes(statement)) return paragraphFirstLines[i] ?? fallbackLine;
///   }
///   return fallbackLine;
/// }
/// ```
pub(crate) fn statement_line(
    place_text: &str,
    paragraph_first_lines: &[usize],
    fallback_line: usize,
    statement: &str,
) -> usize {
    // `enumerate` walks each paragraph line together with its zero-based position.
    let paragraphs = place_text.split('\n');
    for (index, paragraph) in paragraphs.enumerate() {
        // `contains` tests whether the statement text lies inside this normalized paragraph.
        if paragraph.contains(statement) {
            // `get` answers the recorded first line of that paragraph, or `None` when the lists disagree.
            let recorded: Option<&usize> = paragraph_first_lines.get(index);
            if let Some(line) = recorded {
                // `*line` copies the line number out of the borrowed list.
                return *line;
            }
            return fallback_line;
        }
    }
    return fallback_line;
}

/// What:
///     Adds the two plain-text lines of one shown place.
/// Why:
///     Check and report call this method instead of repeating the layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ShownPlace { plainLines(): [string, string] }
/// ```
impl ShownPlace<'_> {
    /// What:
    ///     Builds the two plain-text lines of this place:
    ///     `  path:line: innermost heading` and `    "shortened statement"`.
    /// Why:
    ///     Both the check and report outputs show a place with these same two lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plainLines(): [string, string] {
    ///   return [`  ${this.path}:${this.line}: ${innermostHeading(this.titles)}`, `    "${shortenPlaceText(this.statement)}"`];
    /// }
    /// ```
    pub(crate) fn plain_lines(&self) -> [String; 2] {
        // `innermost_heading` turns the full title path into the heading a person sees first.
        let heading: &str = innermost_heading(self.titles);
        // `format!` builds the first line with the path, paragraph line and innermost heading.
        let first: String = format!("  {}:{}: {heading}", self.path, self.line);
        // `shorten_place_text` cuts the statement to the report's readable length.
        let shortened: String = shorten_place_text(self.statement);
        // `format!` puts the shortened statement in double quotes on the indented second line.
        let second: String = format!("    \"{shortened}\"");
        return [first, second];
    }
}

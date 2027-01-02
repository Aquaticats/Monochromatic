//! Hover content as plain text.
//!
//! editord shows hover content with the browser's `textContent`,
//!  so Markdown arrives unrendered,
//! code fences included.
//!  This view also shows plain text,
//!  but drops the fence lines,
//!  which carry no information without rendering,
//!  writes the characters HTML codes stand for,
//!  and bounds the length so one answer cannot stall layout.

/// The reply's hover content.
use ide_app::language::reply::HoverText;

/// Longest text shown,
///  in characters;
///  the rest is replaced by an ellipsis line.
///  Chosen,
///  not measured:
/// about forty screens of a 60-character popup,
///  far beyond what a reader scrolls through.
const LIMIT: usize = 8000;

/// True for a Markdown code-fence line,
///  such as "```rust" or "~~~".
fn fence(line: &str) -> bool {
    // `trim_start` drops leading blanks; `starts_with` tests the prefix.
    let trimmed = line.trim_start();
    return trimmed.starts_with("```") || trimmed.starts_with("~~~");
}

/// The HTML codes servers write into Markdown,
///  each with the text it stands for.
///  `ty` indents the lines of a Python description with `&nbsp;`;
///  the others are the characters Markdown writers have to escape.
const CODES: &[(&str, &str)] = &[
    ("&nbsp;", " "),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&#39;", "'"),
    ("&amp;", "&"),
];

/// What:
///  Append one Markdown line outside a code block with its HTML codes written out.
///  `&mut String` lends the growing text for modification.
/// Why:
///  A code between backticks is literal in Markdown and stays as it is,
///  and a code this table does not hold stays too.
///  The line is read once from left to right,
///  so a character a code stands for is never read as the start of another code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendDecoded(shown: string[], line: string): void
/// ```
fn push_decoded(
    shown: &mut String,
    line: &str,
) {
    let mut literal = false;
    let mut rest = line;
    while let Some(next) = rest.chars().next() {
        if next == '`' {
            literal = !literal;
        }
        let mut taken = next.len_utf8();
        let mut written = &rest[..taken];
        if next == '&' && !literal {
            for (code, text) in CODES {
                if rest.starts_with(code) {
                    taken = code.len();
                    written = text;
                    break;
                }
            }
        }
        shown.push_str(written);
        rest = &rest[taken..];
    }
}

/// What:
///  Turn hover content into the text the popup shows.
///  `&HoverText` is lent read-only;
///       the answer is an owned `String`.
/// Why:
///  Markdown fence lines are dropped,
///  HTML codes outside code become the characters they stand for,
///  runs of blank lines collapse to one,
///  the ends are trimmed,
///  and very long content is cut at `LIMIT` characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plain(hover: HoverText): string {
///   const lines = hover.text.split('\n').filter(line => !hover.markdown || !isFence(line)).map(decodeOutsideCode);
///   return collapseBlankRuns(lines).join('\n').trim().slice(0, LIMIT);
/// }
/// ```
pub(super) fn plain(hover: &HoverText) -> String {
    // `String::new()` is an empty owned text that grows line by line.
    let mut joined = String::new();
    let mut first = true;
    let mut blank = false;
    let mut code_block = false;
    for line in hover.text.lines() {
        if hover.markdown && fence(line) {
            code_block = !code_block;
            continue;
        }
        // A run of blank lines is kept as one.
        let empty = line.trim().is_empty();
        if empty && blank {
            continue;
        }
        blank = empty;
        if !first {
            joined.push('\n');
        }
        first = false;
        if hover.markdown && !code_block {
            push_decoded(&mut joined, line);
        } else {
            joined.push_str(line);
        }
    }
    let trimmed = joined.trim();
    // `chars().count()` counts characters, not bytes, like the limit does.
    if trimmed.chars().count() <= LIMIT {
        // `to_string` copies the borrowed trimmed text into an owned `String`.
        return trimmed.to_string();
    }
    // `take` keeps the first `LIMIT` characters; `collect` gathers them into a new `String`.
    let cut: String = trimmed.chars().take(LIMIT).collect();
    return format!("{cut}\n…");
}

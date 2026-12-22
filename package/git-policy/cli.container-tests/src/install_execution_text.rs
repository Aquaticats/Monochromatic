//! What:
//!  End trimming for text the install command prints,
//!  using the captured ECMAScript whitespace set.
//! Why:
//!  The captured command trims only the end of a lock diff and a journal answer,
//!  while the repository already ports the full ECMAScript trim for this package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.trimEnd();
//! ```

/// Import the shared JavaScript trimming rule for the install text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trim()
/// ```
use crate::installation_javascript_text::javascript_trimmed;

/// What:
///  `javascript_trim_end` returns `text` without trailing ECMAScript whitespace.
///  Its sibling `javascript_trimmed` also removes leading whitespace.
/// Why:
///  A captured lock diff and service journal answer are printed with only
///  their trailing whitespace removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptTrimEnd(text: string): string { return text.trimEnd(); }
/// ```
pub fn javascript_trim_end(text: &str) -> &str {
    // What:
    //  `trimmed` borrows the shared full trim, which starts after leading
    //  whitespace and ends before trailing whitespace.
    // Why:
    //  The shared helper holds the exact ECMAScript whitespace set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = javascriptTrimmed(text);
    // ```
    let trimmed: &str = javascript_trimmed(text);
    // What:
    //  An empty trim means every character was whitespace.
    // Why:
    //  Trimming the end of an all-whitespace text is the empty string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trimmed === '') return '';
    // ```
    if trimmed.is_empty() {
        // What: `""` is the empty borrowed string literal.
        // Why:  The result has no characters to keep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return "";
    }
    // What:
    //  `start` is the byte offset where the first kept character begins.
    // Why:
    //  Keeping the original leading whitespace requires slicing before `trimmed`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = text.find(trimmed);
    // ```
    let start: usize = text
        .find(trimmed)
        .expect("the trimmed slice is a substring of the input");
    // What:
    //  `end` is the byte offset just after the last kept character.
    // Why:
    //  The slice from the text start through the last kept character keeps
    //  leading whitespace and drops only the trailing whitespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = start + trimmed.length;
    // return text.slice(0, end);
    // ```
    let end: usize = start + trimmed.len();
    // What: `&text[..end]` borrows the prefix through the last kept character.
    // Why:  The function returns a slice of the original text without copying.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(0, end);
    // ```
    return &text[..end];
}

//! Quotes one shell word for a POSIX shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // quoting-a-word-for-a-posix-shell.ts
//! ```

/// What:
///     One shell word quoted so a POSIX shell reads it back as that word alone.
/// Why:
///     A single quote cannot stand inside a single-quoted word,
///     so each quote closes the quote,
///     escapes itself and reopens it.
///     The library `quoting-a-word-for-every-shell` is not used because it spells some words differently,
///     and these lines must stay today's byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function posixQuotedWord(word: string): string {
///   return `'${word.replaceAll("'", `'\\''`)}'`;
/// }
/// ```
pub(crate) fn posix_quoted_word(word: &str) -> String {
    return format!("'{}'", word.replace('\'', "'\\''"));
}

//! What:
//!  The single-quote shell word spelling the rented checkout scripts use.
//! Why:
//!  The machine's shell receives a commit and remote URL as one word each.
//!  Every single quote is closed,
//!  escaped and reopened so the shell reads the script byte for byte.
//!  This matches `shellQuote` from the guest command-line helper;
//!  the wrapper's printed-command
//!  quoting deliberately leaves bare words unquoted,
//!  so it is not the same spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const escaped = script.replaceAll("'", "'\\''");
//! return `'${escaped}'`;
//! ```

/// Quote one text as one single-quoted shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shellQuote(script);
/// ```
pub fn shell_quote(script: &str) -> String {
    // What: `replace` borrows each piece and builds a new String with every single quote escaped.
    // Why:  inside single quotes a literal quote is written by closing, escaping and reopening.
    let escaped: String = script.replace("'", "'\\''");
    // What: `format!` wraps the escaped text in opening and closing single quotes.
    // Why:  the caller places this word into the generated shell script.
    return format!("'{escaped}'");
}

//! The `ime` control verb:
//!  reports the input method's composition,
//!  caret and candidate placement.

/// Sibling protocol types.
use super::Command;

/// Parse the `ime` command,
/// which takes no arguments.
///
/// What:
///      `pub(super) fn parse(tokens: &mut std::str::SplitWhitespace) -> Result<Command, String>`.
/// Why:
///       A trailing word is a typo and must fail whole instead of being ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIme(tokens: string[]): Command { if (tokens.length > 0) throw "ime takes no arguments"; return { kind: "ime" }; }
/// ```
pub(super) fn parse(tokens: &mut std::str::SplitWhitespace) -> Result<Command, String> {
    if tokens.next().is_some() {
        return Err("ime takes no arguments".to_string());
    }
    return Ok(Command::Ime);
}

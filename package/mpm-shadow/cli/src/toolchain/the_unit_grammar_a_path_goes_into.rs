//! What:
//! How a path is written into the three settings of the two unit files that start the cleanup pass,
//! and the refusal of a path a unit file cannot carry at all.
//! Why:
//! A unit file is another program's syntax,
//! and the settings this tool writes a path into parse their values by their own rules:
//!
//! - `PathExists=` and `WorkingDirectory=` take the rest of the line as one path,
//!   and resolve `%` specifiers while loading
//!   (`man 5 systemd.path`,
//!   `PathExists=`;
//!   `man 5 systemd.exec`,
//!   `WorkingDirectory=`;
//!   `man 5 systemd.unit`,
//!   "SPECIFIERS":
//!   "Many settings resolve specifiers which may be used to write generic unit files referring to runtime or unit
//!   parameters that are replaced when the unit files are loaded"),
//!   so a `%` in a path is written `%%`,
//!   which the same page gives as the way to write one percent sign.
//! - `ExecStart=` is a command line.
//!   Its reader says each line "is unquoted using the rules described in "Quoting" section in systemd.syntax(7)",
//!   that "The first item becomes the command to execute",
//!   and that "the subsequent items the arguments"
//!   (`man 5 systemd.service`,
//!   "COMMAND LINES").
//!   So a space in a path would split it into two words unless the path is quoted,
//!   and the quoting rules make a backslash doubled and a double quote escaped
//!   (`man 7 systemd.syntax`,
//!   "QUOTING":
//!   "any backslashes should be doubled").
//!   The same command line accepts percent specifiers and expands dollar variables,
//!   where a literal dollar sign is written "$$",
//!   so a command word doubles both.
//! - A line break ends a setting's value,
//!   and a value's leading and trailing whitespace is dropped while the line is read:
//!   "Whitespace immediately before or after the "=" is ignored" (`man 7 systemd.syntax`,
//!   "INTRODUCTION").
//!   No quoting carries either into a unit file,
//!   so a path holding a control character,
//!   or one that begins or ends with a space,
//!   is refused before a file is written,
//!   in a sentence naming the path and the character.
//!   A path whose bytes are not text is refused the same way,
//!   because a unit file is text and the manager reads it as UTF-8.
//! A caller imports this module and never writes a path into a unit file itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-unit-grammar-a-path-goes-into.ts
//! export function asASingleValue(aPath: string): string      // throws on a path no unit file can carry
//! export function asACommandWord(aPath: string): string      // throws on the same
//! ```

/// Imports the borrowed path type,
/// which is what both settings take,
/// whose owning sibling is `PathBuf`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with,
/// whose `failure` case ends the command with exit 1.
use super::error::ToolchainError;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The character a single-value setting cannot carry,
/// when there is one,
/// named as a person reads it.
/// Why:
/// Two states have no spelling in a unit file:
/// a control character,
/// which the line reader treats as the end of the value or drops,
/// and a space at either end of the value,
/// which the reader strips
/// (`man 7 systemd.syntax`,
/// "INTRODUCTION").
/// A sentence that named only "a character" would leave a person looking for something they cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCharacterNoUnitFileCarries = (text: string): string | undefined => { ... }
/// ```
fn the_character_no_unit_file_carries(text: &str) -> Option<String> {
    for (index, character) in text.chars().enumerate() {
        // What: every character below the space, and the delete character, is one the line reader cannot carry.
        // Why: `\n` and `\r` end the line, and a tab at either end is stripped with the rest of the whitespace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (codePoint < 0x20 || codePoint === 0x7f) return nameOf(codePoint)
        // ```
        let code_point: u32 = u32::from(character);
        if code_point < 0x20 || code_point == 0x7f {
            let named: String = match character {
                '\n' => String::from("a line break, which ends the setting's value"),
                '\r' => String::from("a carriage return, which ends the setting's value"),
                '\t' => String::from("a tab, which the line reader strips"),
                _ => format!(
                    "the control character 0x{code_point:02x}, which the line reader cannot carry"
                ),
            };
            return Some(format!("{named} (at byte {index} of the path)"));
        }
    }
    // What: a space at either end of the value, which the line reader drops while it reads the line.
    // Why: the path would then name a folder that is not the one the tool computed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text !== text.trim()) return 'a space at one end of the path, which the line reader strips'
    // ```
    if text.starts_with(' ') {
        return Some(String::from(
            "a space at the start of the path, which the line reader strips",
        ));
    }
    if text.ends_with(' ') {
        return Some(String::from(
            "a space at the end of the path, which the line reader strips",
        ));
    }
    return None;
}

/// What:
/// `fn the_text_of(a_path: &Path) -> Result<&str, ToolchainError>` answers a path's own text,
/// or the refusal of a path whose bytes are not text.
/// Why:
/// A unit file is UTF-8,
/// and `Path::display` would replace a byte it cannot show with the replacement character,
/// which names another folder than the one the pass would then run in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTextOf = (aPath: string): string => aPath   // throws when the bytes are not UTF-8
/// ```
fn the_text_of(a_path: &Path) -> Result<&str, ToolchainError> {
    return match a_path.to_str() {
        Some(text) => Ok(text),
        None => Err(ToolchainError::failure(format!(
            "the path {} holds bytes that are not text, and a unit file is text, so no unit file can carry it",
            shown_in_a_sentence(a_path)
        ))),
    };
}

/// What:
/// `pub(super) fn as_a_single_value(a_path: &Path) -> Result<String, ToolchainError>` writes a path the way
/// `PathExists=` and `WorkingDirectory=` read one.
/// Why:
/// Those settings take the whole rest of the line and resolve `%` specifiers,
/// so the only character that needs writing differently is the percent sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asASingleValue(aPath: string): string { refuseWhatNoUnitFileCarries(aPath); return aPath.split('%').join('%%') }
/// ```
pub(super) fn as_a_single_value(a_path: &Path) -> Result<String, ToolchainError> {
    let text: &str = the_text_of(a_path)?;
    // What: the character this setting cannot carry, if the path holds one.
    // Why: a value written with a line break in it is two settings, and the second is no setting of the unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = theCharacterNoUnitFileCarries(text); if (refused !== undefined) throw refusal(aPath, refused)
    // ```
    if let Some(refused) = the_character_no_unit_file_carries(text) {
        return Err(the_refusal(a_path, &refused));
    }
    return Ok(text.replace('%', "%%"));
}

/// What:
/// `pub(super) fn the_path_a_single_value_spells(written: &str) -> String` reads the path back out of the text one
/// single-value setting holds,
/// where `%%` is its own way of spelling one percent sign.
/// Why:
/// A reader that has to name the folder an earlier release's unit watched would otherwise name a folder with a
/// doubled sign in a line a person reads, and every percent sign the writer above met was doubled,
/// so replacing each `%%` with `%` is its exact inverse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePathASingleValueSpells = (written: string): string => written.split('%%').join('%')
/// ```
pub(super) fn the_path_a_single_value_spells(written: &str) -> String {
    // What: `written.replace("%%", "%")` rewrites every two percent signs as one, left to right.
    // Why: a path holding one percent sign was written as two, so this reads back the path the writer was given,
    //  and a path holding two was written as four and comes back as two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written.replace(/%%/g, '%')
    // ```
    return written.replace("%%", "%");
}

/// What:
/// `pub(super) fn as_a_command_word(a_path: &Path) -> Result<String, ToolchainError>` writes a path the way one word
/// of `ExecStart=` is read.
/// Why:
/// That setting splits its line into words and unquotes each,
/// so a space needs the quotes,
/// a backslash and a double quote need the escapes the quoting rules give them,
/// a percent sign needs doubling for the specifier reader,
/// and a dollar sign needs doubling for the variable reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asACommandWord(aPath: string): string {
///   refuseWhatNoUnitFileCarries(aPath)
///   const escaped = aPath.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/%/g, '%%').replace(/\$/g, '$$$$')
///   return `"${escaped}"`
/// }
/// ```
pub(super) fn as_a_command_word(a_path: &Path) -> Result<String, ToolchainError> {
    let text: &str = the_text_of(a_path)?;
    // What: the character this setting cannot carry either, refused with the same sentence.
    // Why: a command line holding a line break is two command lines, and a tab would be split away as word space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = theCharacterNoUnitFileCarries(text); if (refused !== undefined) throw refusal(aPath, refused)
    // ```
    if let Some(refused) = the_character_no_unit_file_carries(text) {
        return Err(the_refusal(a_path, &refused));
    }
    // What: the path with the four characters the command-line reader gives a meaning to written so it reads them
    //  as themselves.
    // Why: one pass over the text keeps the escaping order right: a backslash doubled first is not escaped again
    //  by the later passes, which never add a backslash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escaped = text.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/%/g, '%%').replace(/\$/g, '$$$$')
    // ```
    let escaped: String = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    return Ok(format!("\"{escaped}\""));
}

/// What:
/// `fn the_refusal(a_path: &Path, refused: &str) -> ToolchainError` builds the sentence a path no unit file can carry
/// earns.
/// Why:
/// The sentence has to name the path and the exact character,
/// so a person can look for it in the folder's own name and rename the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRefusal = (aPath: string, refused: string): Error => new Error(`${aPath} holds ${refused}, so no unit file can name it; rename the folder so its path holds none of those, then run this command again`)
/// ```
fn the_refusal(
    a_path: &Path,
    refused: &str,
) -> ToolchainError {
    return ToolchainError::failure(format!(
        "the path {} holds {refused}, so no unit file can carry it and nothing was written; rename the folder such \
         that neither the store's path nor the checkout's holds that character, then run this command again",
        shown_in_a_sentence(a_path)
    ));
}

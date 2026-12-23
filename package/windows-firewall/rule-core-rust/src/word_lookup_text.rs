//! What:
//!     Recognizing whether a typed word is a path or a number,
//!     and comparing a word with a program's file name and product name.
//! Why:
//!     The resolver branches on these answers,
//!     so the spelling decisions live in one place beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function candidateMatchesName(candidate: Candidate, loweredWord: string): boolean
//! export function stripMatchingQuotes(text: string): string
//! export function looksLikeWindowsPath(text: string): boolean
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The spelling checks read file names and extensions from a `WindowsPath`
///     and compare product or program names without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::windows_programs::is_windows_itself` recognizes `System`,
///     the core of Windows reported without a path.
/// Why:
///     A person types `System` for it,
///     while a file called `System` or `System.exe` in a folder stays an ordinary program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from './windows_programs.ts';
/// ```
use crate::windows_programs::is_windows_itself;
/// What:
///     `crate::word_lookup_types::{ Candidate, ExistingPath }` are one deduplicated program
///     source entry and one path the caller checked.
/// Why:
///     Name matching reads a candidate's path and product name,
///     and path lookup compares a typed path with the existing paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Candidate, ExistingPath } from './word_lookup_types.ts';
/// ```
use crate::word_lookup_types::{
    Candidate,
    ExistingPath,
};

/// What:
///     `PROGRAM_EXTENSION` is the file extension every Windows program file has.
/// Why:
///     A typed name may leave `.exe` out,
///     and a typed path is a program only when its file name ends with this extension.
pub(crate) const PROGRAM_EXTENSION: &str = ".exe";

/// What:
///     `candidate_matches_name` says whether one candidate has the typed file or product name.
/// Why:
///     A name compares a file name with or without `.exe`,
///     or a product name,
///     without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateMatchesName(candidate: Candidate, loweredWord: string): boolean
/// ```
pub(crate) fn candidate_matches_name(
    candidate: &Candidate,
    lowered_word: &str,
) -> bool {
    // What: Windows itself is named `System` with no `.exe`,
    //       so the typed word `System` matches it exactly and no other word does.
    // Why: `System.exe` and a file called `C:\Tools\System` must never be taken for Windows itself.
    if is_windows_itself(&candidate.path) && lowered_word == "system" {
        return true;
    }
    // `if let Some(file_name) = ... && ...` runs only when a file name exists and matches;
    // `&&` joins the pattern check and the spelling check.
    if let Some(file_name) = candidate.path.file_name()
        && file_name_matches(file_name, lowered_word)
    {
        return true;
    }
    if let Some(product_name) = &candidate.product_name {
        // `.to_lowercase()` allocates the lowercase product name for the comparison.
        return product_name.to_lowercase() == lowered_word;
    }
    return false;
}

/// What:
///     `file_name_matches` compares a typed name with a file name,
///     adding `.exe` when the typed name leaves it out.
/// Why:
///     The person may type `cargo` or `cargo.exe` for the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileNameMatches(fileName: string, loweredWord: string): boolean
/// ```
pub(crate) fn file_name_matches(
    file_name: &str,
    lowered_word: &str,
) -> bool {
    // `String::from` copies the borrowed word into an owned, growable `String`.
    let mut expected: String = String::from(lowered_word);
    if !lowered_word.ends_with(PROGRAM_EXTENSION) {
        // `.push_str` appends the borrowed extension to the owned text.
        expected.push_str(PROGRAM_EXTENSION);
    }
    return file_name.to_lowercase() == expected;
}

/// What:
///     `candidate_contains_word` says whether one candidate's file or product name contains the typed word.
/// Why:
///     A name with no exact match offers these as choices and never as an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateContainsWord(candidate: Candidate, loweredWord: string): boolean
/// ```
pub(crate) fn candidate_contains_word(
    candidate: &Candidate,
    lowered_word: &str,
) -> bool {
    if let Some(file_name) = candidate.path.file_name()
        && file_name.to_lowercase().contains(lowered_word)
    {
        return true;
    }
    if let Some(product_name) = &candidate.product_name
        && product_name.to_lowercase().contains(lowered_word)
    {
        return true;
    }
    return false;
}

/// What:
///     `strip_matching_quotes` removes one pair of surrounding double quotes from a typed word.
/// Why:
///     A pasted path with spaces may keep the quotes around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripMatchingQuotes(text: string): string
/// ```
pub(crate) fn strip_matching_quotes(text: &str) -> &str {
    // What: `.strip_prefix('"')` returns the text after the first quote or `None`;
    //       `match` returns the borrowed text unchanged when either quote is absent.
    // Why: Only one matching pair of surrounding quotes is removed.
    let without_open: &str = match text.strip_prefix('"') {
        Some(rest) => rest,
        None => return text,
    };
    let without_close: &str = match without_open.strip_suffix('"') {
        Some(rest) => rest,
        None => return text,
    };
    return without_close;
}

/// What:
///     `looks_like_windows_path` says whether a typed word is a Windows path rather than a name.
/// Why:
///     A typed path means exactly that file or folder,
///     while a bare word is matched as a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeWindowsPath(text: string): boolean
/// ```
pub(crate) fn looks_like_windows_path(text: &str) -> bool {
    if text.contains('\\') || text.contains('/') {
        return true;
    }
    return has_drive_prefix(text);
}

/// What:
///     `has_drive_prefix` says whether text starts with a letter and a colon.
/// Why:
///     A drive-relative Windows path such as `C:app.exe` has no slash to recognise it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasDrivePrefix(text: string): boolean
/// ```
pub(crate) fn has_drive_prefix(text: &str) -> bool {
    // `chars()` walks whole Unicode characters,
    // and `Option<char>` is either the next character or nothing.
    let mut characters = text.chars();
    let first: Option<char> = characters.next();
    let second: Option<char> = characters.next();
    // `let ... else` returns when the text has fewer than two characters.
    let Some(first_character) = first else {
        return false;
    };
    let Some(second_character) = second else {
        return false;
    };
    return first_character.is_ascii_alphabetic() && second_character == ':';
}

/// What:
///     `is_all_ascii_digits` says whether a non-empty word is only ASCII digit characters.
/// Why:
///     Digits name a line of the last shown list,
///     while a name containing digits is still a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAllAsciiDigits(text: string): boolean
/// ```
pub(crate) fn is_all_ascii_digits(text: &str) -> bool {
    // `.is_empty()` is true for the empty text, which names no line.
    if text.is_empty() {
        return false;
    }
    // `chars()` walks whole Unicode characters, so no byte is mistaken for a character.
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///     `find_existing_path` looks for a typed path among the paths the caller checked.
/// Why:
///     Whether a path exists and which kind it is comes from the caller,
///     compared without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findExistingPath(paths: ExistingPath[], typed: WindowsPath): ExistingPath | undefined
/// ```
pub(crate) fn find_existing_path<'a>(
    paths: &'a [ExistingPath],
    typed: &WindowsPath,
) -> Option<&'a ExistingPath> {
    // What: `'a` names the lifetime of the borrowed `paths` slice;
    //       the returned `Option<&'a ExistingPath>` borrows from it, so it cannot outlive it.
    // Why: The caller's existing path entry is lent back without copying it.
    for existing in paths {
        // `&existing.path == typed` compares two borrowed `WindowsPath` values case-insensitively.
        if &existing.path == typed {
            // `Some(existing)` lends the found path entry to the caller.
            return Some(existing);
        }
    }
    return None;
}

/// What:
///     `has_exe_extension` says whether a path's file name ends with `.exe` without regard to case.
/// Why:
///     A file that is not a program of that kind gets its own result instead of an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasExeExtension(path: WindowsPath): boolean
/// ```
pub(crate) fn has_exe_extension(path: &WindowsPath) -> bool {
    let file_name: &str = match path.file_name() {
        Some(name) => name,
        None => return false,
    };
    return file_name.to_lowercase().ends_with(PROGRAM_EXTENSION);
}

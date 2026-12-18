//! What:
//!  A name's bytes as text,
//!  and the last name in a worktree's path.
//! Why:
//!  The name policy judges text,
//!  and a worktree's name is the last part of the path it was given;
//!  both readings are asked by more than one command's rules,
//!  so they sit below the files that ask them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! lastPathComponent({ path: '../ccc-push' }); // 'ccc-push'
//! ```

/// The byte a worktree path is split on.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_slash;
/// What:
///  `fn text_of({ bytes }) -> Option<String>` turns a name's bytes into text,
///  or answers nothing.
///  `&[u8]` borrows the bytes;
///  `Option<String>` is the owned text or nothing,
///  where the sibling `Result<String, _>` would demand a failure the caller has nothing to do with.
/// Why:
///  The classifier reads text,
///  and a name that is not UTF-8 is left to Git rather than judged on bytes nobody can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf({ bytes }): string | undefined {
///   try { return new TextDecoder('utf-8', { fatal: true }).decode(bytes); } catch { return undefined; }
/// }
/// ```
pub(crate) fn text_of(bytes: &[u8]) -> Option<String> {
    // What: `std::str::from_utf8(bytes)` answers `Result<&str, Utf8Error>`; `.ok()` keeps the success and drops
    //       the error, which no caller reads.
    // Why:  Only text can be classified, and a bad name is Git's to refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = decode(bytes);
    // ```
    let text: &str = std::str::from_utf8(bytes).ok()?;
    // What: `.to_string()` makes an owned copy of the borrowed text.
    // Why:  The caller keeps the name after this call returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Some(text.to_string());
}

/// What:
///  `fn last_path_component({ path }) -> &[u8]` answers the last name in a path:
///  `ccc-push` for `../ccc-push/`.
///  `&[u8]` borrows both the path and the answer.
/// Why:
///  A worktree's name is the last part of the path it was given,
///  and the directories above it say where it lives,
///  not what it is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastPathComponent({ path }): Uint8Array {
///   return path.split('/').filter(Boolean).at(-1) ?? new Uint8Array();
/// }
/// ```
pub(crate) fn last_path_component(path: &[u8]) -> &[u8] {
    // What: `&[]` is an empty borrowed slice, the answer for a path with no name in it.
    // Why:  A path of separators alone names nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let last: Uint8Array = new Uint8Array();
    // ```
    let mut last: &[u8] = &[];
    // What: `.split(|byte| ...)` cuts the bytes at each slash; `|byte|` is a closure taking one borrowed byte, and
    //       `b'/'` is the byte a slash is.
    // Why:  Every non-empty piece is a later name than the one before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const piece of path.split('/')) { if (piece.length > 0) last = piece; }
    // ```
    for piece in path.split(is_slash) {
        if !piece.is_empty() {
            last = piece;
        }
    }
    return last;
}

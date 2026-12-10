//! What:
//!  The questions a scan of text asks of one byte,
//!  each answered once for the whole crate:
//!  whether the byte is the NUL that ends a record of a `-z` listing,
//!  whether it is the line feed that ends a line,
//!  whether it is the space that separates two words,
//!  whether it is the slash that separates two parts of a path,
//!  which four bytes Git's own word splitting calls whitespace,
//!  and the slash question about a character rather than a byte.
//! Why:
//!  Debt ledger item 12 counted 104 copies of four one-line byte tests in 81 files,
//!  each named in its own file because a scan hands a named function to `split` or `position`
//!  where a closure would stand (`rust/avoidable-closure`),
//!  and 104 copies of one answer are 104 places a change of that answer has to find.
//!  A file that asks one of these questions calls this file's answer and keeps the reason it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isNulByte = (byte: number): boolean => byte === 0x00;
//! const isLineFeedByte = (byte: number): boolean => byte === 0x0a;
//! const isSpaceByte = (byte: number): boolean => byte === 0x20;
//! const isSlash = (byte: number): boolean => byte === 0x2f;
//! ```

/// What:
///  Whether `byte` is the zero byte Git writes after each record of a `-z` listing
///  (`git ls-files -z`,
///  `git status -z`,
///  `git for-each-ref -z`,
///  `git check-attr -z`).
///  A record,
///  and the two halves of a `--stage` line,
///  are separated by this byte alone,
///  because a path may hold every other byte.
///  `&u8` borrows the byte,
///  which is the shape a scan hands one over in.
/// Why:
///  A scan of a listing splits it on this answer,
///  and one answer for the crate means two scans cannot disagree about where a record ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNulByte = (byte: number): boolean => byte === 0x00;
/// ```
pub(crate) fn is_nul_byte(byte: &u8) -> bool {
    // `*byte` is the byte the borrow points at, read out of it.
    return *byte == 0;
}

/// What:
///  Whether `byte` is the line feed that ends a line of Git's output or of a text Git wrote,
///  as `git rev-list`,
///  `git cat-file --batch` and a reflog line end one.
///  `&u8` borrows the byte,
///  as `split`,
///  `split_inclusive` and `position` hand one over.
/// Why:
///  A scan that reads a text line by line names this answer once for the crate,
///  so the byte every one of them splits on is one byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLineFeedByte = (byte: number): boolean => byte === 0x0a;
/// ```
pub(crate) fn is_line_feed_byte(byte: &u8) -> bool {
    // The borrow read out, as above.
    return *byte == b'\n';
}

/// What:
///  Whether `byte` is the space that separates two words:
///  the mode,
///  the object name and the stage of a `--stage` entry,
///  the fields of a reflog line,
///  the fields of a `mountinfo` line,
///  and the key of a pointer from its value.
///  `&u8` borrows the byte.
/// Why:
///  Every one of those scans splits on the space byte alone,
///  which is narrower than the whitespace class below:
///  a TAB in a `--stage` entry is no separator,
///  and no caller of this answer treats it as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSpaceByte = (byte: number): boolean => byte === 0x20;
/// ```
pub(crate) fn is_space_byte(byte: &u8) -> bool {
    // The borrow read out, as above.
    return *byte == b' ';
}

/// What:
///  Whether `byte` is `/`,
///  the separator of Git pathnames and of the components of a path this wrapper reads.
///  `&u8` borrows the byte,
///  as `split`,
///  `rsplit` and `position` hand one over.
/// Why:
///  A path is split on this byte to find its last component or its parts,
///  and every one of those scans asks the same question of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlash = (byte: number): boolean => byte === 0x2f;
/// ```
pub(crate) fn is_slash(byte: &u8) -> bool {
    // The borrow read out, as above.
    return *byte == b'/';
}

/// What:
///  Whether `byte` is whitespace to Git's `split_cmdline`.
///  `GIT_SPACE` is space,
///  TAB,
///  LF and CR,
///  and nothing else:
///  a vertical tab and a form feed are `GIT_CNTRL` in the same table.
///  `&u8` borrows the byte.
/// Why:
///  `split_cmdline` separates the words of an alias value on `isspace`,
///  which `git-compat-util.h` maps to `sane_isspace` over the `sane_ctype` table
///  (`ctype.c`),
///  so a wider class here splits a word Git keeps whole and runs a command Git never runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isGitSpaceByte = (byte: number): boolean => [' ', '\t', '\n', '\r'].includes(String.fromCharCode(byte));
/// ```
pub(crate) fn is_git_space_byte(byte: &u8) -> bool {
    // The borrow read out once, then tested against four byte literals with one pattern.
    let value: u8 = *byte;
    // `matches!` tests the value against the four alternatives a `switch` would have to spell out.
    return matches!(value, b' ' | b'\t' | b'\n' | b'\r');
}

/// What:
///  Whether `character` is `/`,
///  asked of a character rather than of a byte,
///  because `str::split` takes a `char` as its separator.
///  `char` is one Unicode scalar value,
///  where `u8` is one byte of it.
/// Why:
///  A `char` cannot be cut down to a byte:
///  `'į'` is U+012F,
///  whose low byte is 0x2F,
///  so a cast would call a character a slash that is not one,
///  and this answer is the one that keeps that cast out of the callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlashCharacter = (character: string): boolean => character === '/';
/// ```
pub(crate) fn is_slash_character(character: char) -> bool {
    return character == '/';
}

/// The questions' own controls:
///  the count that holds a copy from creeping back,
///  and one control for each answer above.
#[cfg(test)]
#[path = "the_bytes_that_separate_lines_paths_and_words_tests.rs"]
mod tests;

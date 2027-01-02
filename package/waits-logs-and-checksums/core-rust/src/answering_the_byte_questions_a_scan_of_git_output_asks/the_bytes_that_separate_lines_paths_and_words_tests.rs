//! Controls for reading the bytes that separate lines,
//! paths and words.
//! Why:
//!  A scan of Git's output splits it on these answers,
//!  and each sibling answer keeps a boundary it must not cross.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(isSlash(0x2f)).toBe(true); expect(isSlash(0x5c)).toBe(false);
//! ```

use super::*;

/// What:
///  The NUL answer is true of zero and false of every other byte of the five tried,
///  which are the two a path holds every day and the three that separate or end something else.
/// Why:
///  A scan of a `-z` listing splits on this answer,
///  so a byte it answers true to that is not zero cuts a path in half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isNulByte(0)).toBe(true);
/// for (const byte of [0x61, 0x2f, 0x20, 0x0a, 0x09]) expect(isNulByte(byte)).toBe(false);
/// ```
#[test]
fn zero_is_the_nul_byte_and_no_other_byte_of_the_five_is() {
    assert!(
        is_nul_byte(&0),
        "zero is the byte a record of a `-z` listing ends at"
    );
    // Two bytes a path holds every day, and three that end a line or separate words and parts.
    // `*b"…"` is one byte string's bytes, taken out of it one at a time, where a list would spell each byte literally.
    for byte in *b"a/ \n\t" {
        assert!(!is_nul_byte(&byte), "{byte} is not the NUL byte");
    }
}

/// What:
///  The line feed answer is true of `b'\n'` and false of the carriage return,
///  the vertical tab and the form feed.
/// Why:
///  Text Git wrote ends a line at the line feed alone;
///  a scan that accepted the carriage return as well would split a CRLF text into lines twice as many,
///  the second of them empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isLineFeedByte(0x0a)).toBe(true);
/// for (const byte of [0x0d, 0x0b, 0x0c, 0x00]) expect(isLineFeedByte(byte)).toBe(false);
/// ```
#[test]
fn the_line_feed_ends_a_line_and_the_carriage_return_does_not() {
    assert!(is_line_feed_byte(&b'\n'), "the line feed ends a line");
    for byte in [b'\r', 0x0b, 0x0c, 0, b' '] {
        assert!(!is_line_feed_byte(&byte), "{byte} does not end a line");
    }
}

/// What:
///  The space answer is true of the space and false of the TAB and the other bytes Git's own word
///  splitting calls whitespace.
/// Why:
///  A `--stage` entry,
///  a reflog line and a `mountinfo` line separate their fields on the space alone,
///  and a wider answer would split a name that holds a TAB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isSpaceByte(0x20)).toBe(true);
/// for (const byte of [0x09, 0x0a, 0x0d, 0x0b]) expect(isSpaceByte(byte)).toBe(false);
/// ```
#[test]
fn the_space_separates_two_words_and_the_tab_does_not() {
    assert!(
        is_space_byte(&b' '),
        "the space separates the fields of a record"
    );
    for byte in [b'\t', b'\n', b'\r', 0x0b] {
        assert!(!is_space_byte(&byte), "{byte} is no field separator here");
    }
}

/// What:
///  The slash answer is true of `/` and false of the backslash,
///  which Git pathnames never hold.
/// Why:
///  A path is split on its slashes to find its last component,
///  so a backslash answered true would cut a name that is one component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isSlash(0x2f)).toBe(true);
/// expect(isSlash(0x5c)).toBe(false);
/// ```
#[test]
fn the_slash_separates_path_parts_and_the_backslash_does_not() {
    assert!(is_slash(&b'/'), "the slash separates two parts of a path");
    for byte in [b'\\', b'.', b' ', 0] {
        assert!(!is_slash(&byte), "{byte} is no path separator");
    }
}

/// What:
///  The wide answer is true of the four bytes `GIT_SPACE` holds,
///  and false of the vertical tab and the form feed,
///  which are `GIT_CNTRL` in the same table,
///  and false of a byte above 127.
/// Why:
///  A class one byte too wide splits a word Git keeps whole and runs a command Git never runs,
///  which is the reason the caller that splits an alias value asks it.
///  The two calls that ask it in `running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/alias_value.rs` are reached by
///  `running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command_tests::alias_values_split_as_git_splits_them`,
///  which splits `a \t  b` and `  a` and a value that ends in a TAB,
///  a line feed and a carriage return,
///  and by `a_value_that_ends_with_whitespace_keeps_gits_empty_last_word`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const byte of [0x20, 0x09, 0x0a, 0x0d]) expect(isGitSpaceByte(byte)).toBe(true);
/// for (const byte of [0x0b, 0x0c, 0x61, 0xe9]) expect(isGitSpaceByte(byte)).toBe(false);
/// ```
#[test]
fn git_space_is_the_four_bytes_gits_word_split_separates_on() {
    // `*b"…"` is the byte string's four bytes, taken out one at a time.
    for byte in *b" \t\n\r" {
        assert!(
            is_git_space_byte(&byte),
            "{byte} is one of the four bytes GIT_SPACE holds"
        );
    }
    // A byte above 127 is no separator either: the class is four bytes and no range.
    for byte in [0x0b, 0x0c, 0x61, 0xe9] {
        assert!(
            !is_git_space_byte(&byte),
            "{byte} is no separator to Git's word splitting"
        );
    }
}

/// What:
///  The character answer is true of `/` and false of a character above U+00FF whose low byte is the slash,
///  and of the backslash.
/// Why:
///  `character as u8` would cut `'į'` U+012F down to 0x2F and call it a slash,
///  so the caller that splits a `str` asks this answer instead of casting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isSlashCharacter('/')).toBe(true);
/// expect(isSlashCharacter('į')).toBe(false); // U+012F, low byte 0x2f
/// ```
#[test]
fn a_character_above_one_byte_is_no_slash_even_when_its_low_byte_is_one() {
    assert!(
        is_slash_character('/'),
        "the slash separates the option's components"
    );
    // `'į'` is U+012F: a character whose low byte is the slash, which a cast would call one.
    assert!(!is_slash_character('į'), "U+012F is not the separator");
    assert!(!is_slash_character('\\'), "the backslash is no separator");
}

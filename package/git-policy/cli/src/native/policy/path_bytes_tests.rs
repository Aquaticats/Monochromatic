//! What:
//!  Controls for the conversions of exact path bytes.
//! Why:
//!  A name that is not UTF-8 must reach Git byte for byte,
//!  and a message must show the closest readable text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(Buffer.from(osString)).toEqual(bytes);
//! ```

/// The conversions under test.
use super::{
    os_from_path_bytes,
    path_message_text,
    quoted_path_text,
};

/// Unix keeps every byte of a name,
/// invalid UTF-8 included.
#[cfg(unix)]
#[test]
fn an_operating_system_string_keeps_every_byte() {
    use std::os::unix::ffi::OsStrExt;
    let every: Vec<u8> = (1..=255).collect();
    assert_eq!(
        os_from_path_bytes(every.as_slice()).as_bytes(),
        every.as_slice()
    );
    assert_eq!(
        os_from_path_bytes(b"caf\xe9.txt").as_bytes(),
        b"caf\xe9.txt"
    );
    assert_eq!(os_from_path_bytes(b"").as_bytes(), b"");
}

/// A message shows a UTF-8 name as it is and replaces each invalid sequence.
#[test]
fn a_message_shows_replacement_characters_for_invalid_bytes() {
    assert_eq!(path_message_text("doc/café.md".as_bytes()), "doc/café.md");
    assert_eq!(path_message_text(b"caf\xe9.txt"), "caf\u{fffd}.txt");
    assert_eq!(path_message_text(b""), "");
}

/// A path that needs no escape is written as its own bytes,
/// and one that needs one is written the way Git writes it:
/// inside double quotes,
/// with its seven named escapes,
/// three octal digits for every other byte it escapes,
/// and every byte that needs none as itself.
/// The expected forms were read from `git ls-tree -r --name-only` of the installed
/// Git 2.56.1 on this host (2026-11-30).
#[test]
fn a_path_is_quoted_the_way_git_quotes_one() {
    assert_eq!(quoted_path_text(b"plain.txt"), "plain.txt");
    assert_eq!(
        quoted_path_text(b"doc/caf\xc3\xa9.md"),
        "\"doc/caf\\303\\251.md\""
    );
    assert_eq!(quoted_path_text(b"#hash.txt"), "#hash.txt");
    assert_eq!(quoted_path_text(b"a: b.txt"), "a: b.txt");
    assert_eq!(quoted_path_text(b"trailing "), "trailing ");
    assert_eq!(quoted_path_text(b"dir\nname.txt"), "\"dir\\nname.txt\"");
    assert_eq!(quoted_path_text(b"tab\there.txt"), "\"tab\\there.txt\"");
    assert_eq!(
        quoted_path_text(b"quote\"here.txt"),
        "\"quote\\\"here.txt\""
    );
    assert_eq!(
        quoted_path_text(b"back\\slash.txt"),
        "\"back\\\\slash.txt\""
    );
    assert_eq!(quoted_path_text(b"bell\x07"), "\"bell\\a\"");
    assert_eq!(quoted_path_text(b"carriage\r"), "\"carriage\\r\"");
    assert_eq!(quoted_path_text(b"escape\x1b"), "\"escape\\033\"");
    assert_eq!(quoted_path_text(b"delete\x7f"), "\"delete\\177\"");
    assert_eq!(quoted_path_text(b"high-\xff"), "\"high-\\377\"");
    assert_eq!(quoted_path_text(b""), "");
}

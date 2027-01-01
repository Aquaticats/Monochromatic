//! What:
//! The controls of the two rules a printed path obeys:
//! the shared one-line form a shell reads as one word,
//! and the shown form a sentence carries on one line.
//! Why:
//! Both rules stand between a folder's name and a person's command line,
//! so each awkward byte is held twice:
//! against what a real shell makes of the shared quoted form,
//! and against the rule that a shown path holds no character a reader cannot see,
//! and the sentence rule is shown to leave every quoted word as it is.
//! The values are file names a kernel accepts:
//! a space,
//! a single quote,
//! a double quote,
//! a line break,
//! a terminal escape,
//! a `$` and a `$( )`,
//! and a soft hyphen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const value of AWKWARD) {
//!   const quoted = shellQuoteOnOneLine(Buffer.from(value));
//!   expect(theWords(quoted)).toEqual([Buffer.from(value)]);
//!   expect(shownInASentence(quoted)).toBe(quoted);
//! }
//! ```

use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line;

use super::shown_in_a_sentence;
use crate::test_scratch::scratch;

/// What:
/// The values a file name may hold that break a printed line,
/// each one a text a kernel accepts in a name.
/// Why:
/// A control that tried only one of them would pass a rule that mends one shape:
/// the space breaks a word,
/// the two quotes change which quoting a reader is inside,
/// the line break ends the line,
/// the escape repaints the terminal,
/// and the `$( )` runs a program if it is ever printed bare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWKWARD: string[] = ['a space', "it's", 'a "double" quote', 'a\nline', 'an\u{1b}[31mescape', 'a $dollar $(id) sign', 'a soft\u{00ad}hyphen'];
/// ```
const AWKWARD: [&str; 7] = [
    "a space",
    "it's",
    "a \"double\" quote",
    "a\nline",
    "an\u{1b}[31mescape",
    "a $dollar $(id) sign",
    "a soft\u{00ad}hyphen",
];

/// What:
/// The words a real `bash` makes of one quoted word,
/// through `set --`,
/// which assigns the positional parameters and starts nothing.
/// Why:
/// A quoted form is only right if the shell a person pastes into reads it back as the path,
/// and this is that shell's own reading of the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsFromBash = (quoted: string): Buffer[] => execFileSync('bash', ['--norc', '--noprofile', '-c', `set -- ${quoted}; for w in "$@"; do printf '%s\\0' "$w"; done`]).split('\0');
/// ```
fn words_from_bash(quoted: &str) -> Vec<Vec<u8>> {
    // What: the script, whose loop writes each positional parameter and a NUL after it.
    // Why: a NUL is the one byte a path cannot hold, so it is the separator that cannot appear inside a word.
    let script: String =
        format!("set -- {quoted}\nfor word in \"$@\"; do printf '%s\\0' \"$word\"; done");
    let ran = Command::new("bash")
        .arg("--norc")
        .arg("--noprofile")
        .arg("-c")
        .arg(script.as_str())
        .output()
        .expect("bash runs");
    assert!(
        ran.status.success(),
        "bash refuses {quoted:?}: {}",
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
    // What: the words the script wrote, which are the bytes between the NULs.
    // Why: the last NUL closes the last word, so the piece after it is the empty remainder and not a word.
    let mut words: Vec<Vec<u8>> = ran
        .stdout
        .split(|byte| return *byte == 0)
        .map(|word| return word.to_vec())
        .collect();
    // What: the empty piece after the last NUL, dropped.
    // Why: an empty word of the command's own is written as one NUL, and that one is a word.
    if words.last().is_some_and(|word| return word.is_empty()) {
        words.pop();
    }
    return words;
}

/// A path of a plain name is printed as it is,
/// so the common command stays readable.
#[test]
fn a_plain_path_is_one_bare_word() {
    let root = scratch();
    let fixture_home = root.path().join("home");
    let path_buf = fixture_home.join(".local/share/monochromatic-dev/toolchain-global");
    let path: &Path = path_buf.as_path();
    let quoted: String = shell_quote_on_one_line(path.as_os_str().as_bytes());
    assert_eq!(quoted, path.to_string_lossy().to_string());
    assert_eq!(
        words_from_bash(&quoted),
        vec![path.as_os_str().as_bytes().to_vec()]
    );
}

/// The empty path is one word a shell reads as the empty text,
/// never no word at all.
#[test]
fn an_empty_path_is_an_empty_word() {
    let quoted: String = shell_quote_on_one_line(b"");
    assert_eq!(quoted, "''");
    assert_eq!(words_from_bash(&quoted), vec![Vec::<u8>::new()]);
}

/// Every awkward value comes back from a real shell as one word with exactly its own bytes.
#[test]
fn an_awkward_path_is_one_word_a_shell_reads_back() {
    for value in AWKWARD {
        let quoted: String = shell_quote_on_one_line(value.as_bytes());
        assert_eq!(
            words_from_bash(&quoted),
            vec![value.as_bytes().to_vec()],
            "the quoted form {quoted:?} reads back as the path {value:?}"
        );
        // What: the quoted form's own bytes, which a printed command is built from.
        // Why: a line break or an escape character in it would end the line or repaint the terminal before the shell
        //  ever read it, so the form has to hold none of them.
        let controls: Vec<u8> = quoted
            .as_bytes()
            .iter()
            .copied()
            .filter(|byte| return *byte < 0x20 || *byte == 0x7f)
            .collect();
        assert!(
            controls.is_empty(),
            "the quoted form {quoted:?} of {value:?} holds no control byte"
        );
    }
}

/// A path that is no text at all keeps its bytes,
/// which a shell reads back through the printable `printf` run.
#[test]
fn a_path_of_bytes_that_are_no_text_keeps_every_byte() {
    let bytes: &[u8] = b"a space \xff and \x1b[31m";
    let quoted: String = shell_quote_on_one_line(bytes);
    assert_eq!(words_from_bash(&quoted), vec![bytes.to_vec()], "{quoted}");
}

/// A word the shared one-line rule quoted is printable ASCII,
/// so the sentence rule changes nothing in it.
#[test]
fn shown_in_a_sentence_changes_nothing_in_a_word_the_one_line_rule_quoted() {
    for value in AWKWARD {
        let quoted: String = shell_quote_on_one_line(value.as_bytes());
        assert_eq!(
            shown_in_a_sentence(Path::new(quoted.as_str())),
            quoted,
            "the sentence rule leaves the quoted word {value:?} as it is"
        );
    }
    let non_utf8: &[u8] = b"a space \xff and \x1b[31m";
    let quoted: String = shell_quote_on_one_line(non_utf8);
    assert_eq!(shown_in_a_sentence(Path::new(quoted.as_str())), quoted);
}

/// An awkward path is shown with every character nobody can see escaped,
/// and nothing else changed.
#[test]
fn an_awkward_path_is_shown_with_the_unseeable_escaped() {
    assert_eq!(shown_in_a_sentence(Path::new("a space")), "a space");
    assert_eq!(shown_in_a_sentence(Path::new("it's")), "it's");
    assert_eq!(
        shown_in_a_sentence(Path::new("a \"double\" quote")),
        "a \"double\" quote"
    );
    assert_eq!(shown_in_a_sentence(Path::new("a\nline")), "a\\nline");
    assert_eq!(
        shown_in_a_sentence(Path::new("an\u{1b}[31mescape")),
        "an\\u{1b}[31mescape"
    );
    assert_eq!(
        shown_in_a_sentence(Path::new("a soft\u{00ad}hyphen")),
        "a soft\u{00ad}hyphen"
    );
    // What: a backslash of the text's own, which is shown as it is.
    // Why: a printed line carries commands whose `"$(printf '...')"` spelling is made of backslashes, so a rule that
    //  doubled every backslash of a line would change the commands in it; the shown form is therefore not one a reader
    //  can read back byte for byte, which the module's own documentation says.
    assert_eq!(shown_in_a_sentence(Path::new("a\\nline")), "a\\nline");
    // What: a backtick of the text's own, which is shown as it is.
    // Why: the backticks of a printed sentence delimit the commands in it, so escaping every backtick of a line would
    //  break those; a path holding one still ends a span, which the report of this round records.
    assert_eq!(shown_in_a_sentence(Path::new("a `b` c")), "a `b` c");
    // What: a tab and a carriage return, which are two more characters a reader cannot see.
    // Why: a carriage return puts the rest of the line over what came before it.
    assert_eq!(shown_in_a_sentence(Path::new("a\tb\rc")), "a\\tb\\rc");
}

/// No shown path holds a character a reader cannot see,
/// in any of the awkward values.
#[test]
fn no_shown_path_holds_a_character_nobody_can_see() {
    for value in AWKWARD {
        let shown: String = shown_in_a_sentence(Path::new(value));
        let unseeable: String = shown
            .chars()
            .filter(|character| return character.is_control())
            .collect();
        assert!(
            unseeable.is_empty(),
            "the shown form {shown:?} of {value:?} holds no control character"
        );
        assert!(
            !shown.contains('\n'),
            "the shown form {shown:?} of {value:?} ends no line"
        );
    }
}

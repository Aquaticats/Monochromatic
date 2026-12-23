//! What:
//!     Tests for cleaning stranger text and building the fixed display sentences.
//! Why:
//!     Hostile file names must not add lines,
//!     reorder text or grow the layout.
//! 
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('display text', () => { ... });
//! ```

/// Import the text helpers under test.
/// What:
///     `crate::display_text` holds cleaning,
/// the path display helper and the message and signer sentences from this crate.
/// Why:
///     Tests call each helper directly with hostile input.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clean_display_text, display_path, message_sentence, signer_sentence } from './display_text';
/// ```
use crate::display_text::{
    clean_display_text,
    display_path,
    message_sentence,
    signer_sentence,
};

/// Import the question parser used by the sentence tests.
/// What:
///     `crate::question::parse_line` turns a question JSON line into typed values.
/// Why:
///     Sentence tests use complete question lines so protocol and address stay in one place.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse_line } from './question';
/// ```
use crate::question::parse_line;

/// What:
///     Checks that line breaks,
///     tabs and control characters become collapsed spaces.
/// Why:
///     A file name with newlines must not fake a second visual line.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('line breaks and controls become spaces', () => { ... });
/// ```
#[test]
fn line_breaks_and_controls_collapse_to_spaces() {
    // What: Clean text containing newline, CRLF, tab and NUL chars.
    // Why: Every run must collapse into one space and none may survive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleaned = cleanDisplayText('a\nb\r\nc\td\u0000e');
    // ```
    let cleaned = clean_display_text("a\nb\r\nc\td\u{0000}e");
    assert_eq!(cleaned, "a b c d e");
}

/// What:
///     Checks that leading and trailing whitespace is removed and repeated spaces collapse.
/// Why:
///     The layout must not shift because of padding characters in a name.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('whitespace trimmed and collapsed', () => { ... });
/// ```
#[test]
fn surrounding_and_repeated_whitespace_is_trimmed() {
    // What: Clean text with leading, trailing and repeated spaces.
    // Why: The visible result is one trimmed line with single spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cleanDisplayText('   a   b   ')).toBe('a b');
    // ```
    assert_eq!(clean_display_text("   a   b   "), "a b");
}

/// What:
///     Checks that direction marks,
///     overrides,
///     isolates,
///     zero-width joiners and byte-order marks disappear without leaving gaps.
/// Why:
///     These invisible characters could reorder the path or hide text.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('direction marks removed', () => { ... });
/// ```
#[test]
fn invisible_direction_and_format_marks_are_removed() {
    // What: Surround a word with right-to-left override, isolate and mark chars.
    // Why: Every invisible control must vanish leaving the visible text intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = '\u202Eevil\u202C\u200F\u2066x\u2069\u200B\uFEFF\u061C\u00AD';
    // ```
    let input = "\u{202E}evil\u{202C}\u{200F}\u{2066}x\u{2069}\u{200B}\u{FEFF}\u{061C}\u{00AD}";
    assert_eq!(clean_display_text(input), "evilx");
}

/// What:
///     Checks that line and paragraph separators also become spaces.
/// Why:
///     Unicode separators render as line breaks in some fonts.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('unicode separators become spaces', () => { ... });
/// ```
#[test]
fn unicode_line_and_paragraph_separators_become_spaces() {
    // What: Clean a string containing U+2028 and U+2029.
    // Why: Both are line-breaking separators outside the control range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cleanDisplayText('a\u2028b\u2029c')).toBe('a b c');
    // ```
    assert_eq!(clean_display_text("a\u{2028}b\u{2029}c"), "a b c");
}

/// What:
///     Checks that multi-byte characters survive cleaning whole.
/// Why:
///     A byte-wise cleaning pass would split `é` and produce broken UTF-8.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('multi-byte characters survive', () => { ... });
/// ```
#[test]
fn multi_byte_characters_are_kept_whole() {
    // What: Clean a path containing accented and non-Latin characters.
    // Why: The characters must remain exactly as the file system reported them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(cleanDisplayText('C:/café/雪.exe')).toBe('C:/café/雪.exe');
    // ```
    assert_eq!(
        clean_display_text("C:\\caf\u{00E9}\\雪.exe"),
        "C:\\caf\u{00E9}\\雪.exe"
    );
}

/// What:
///     Checks that a very long name does not panic or shrink during cleaning.
/// Why:
///     Cleaning must stay a linear pass;
///     the fixed path area and elision handle the visual fit without cutting valid path text here.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('very long text', () => { ... });
/// ```
#[test]
fn very_long_text_is_cleaned_linearly_and_kept_whole() {
    // What: Build a ten-thousand-character name with one hostile newline inside.
    // Why: The cleaning pass must handle the whole input without recursion or
    //      a stack overflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const long = 'a'.repeat(5000) + '\n' + 'b'.repeat(5000);
    // ```
    let mut long = "a".repeat(5000);
    long.push('\n');
    long.push_str(&"b".repeat(5000));
    // What: Clean the long text.
    // Why: The result length shows the newline became one space and nothing was cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleaned = cleanDisplayText(long);
    // ```
    let cleaned = clean_display_text(&long);
    assert_eq!(cleaned.len(), 10001);
    assert!(cleaned.starts_with("aaa"));
    assert!(cleaned.ends_with("bbb"));
    assert!(!cleaned.contains('\n'));
}

/// What:
///     Checks the signed and unsigned signature lines,
///     including cleaning of the signer text and the blank-signer fallback.
/// Why:
///     Both owner wordings and hostile signer text matter for layout safety.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('signer sentences', () => { ... });
/// ```
#[test]
fn signer_sentences_cover_signed_unsigned_and_hostile() {
    // What: Check the signed sentence with a plain signer name.
    // Why: This is the Lenovo wording from the accepted design.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(signerSentence('Lenovo')).toBe('Signed by Lenovo. Your answer also covers its updates.');
    // ```
    assert_eq!(
        signer_sentence(Some("Lenovo")),
        "Signed by Lenovo. Your answer also covers its updates."
    );
    assert_eq!(signer_sentence(None), "Not signed.");
    assert_eq!(signer_sentence(Some("   ")), "Not signed.");
    // What: Clean a signer name carrying a newline and a direction mark.
    // Why: The sentence must stay one line without invisible reordering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(signerSentence('Ac\nme\u202E')).toBe('Signed by Ac me. Your answer also covers its updates.');
    // ```
    assert_eq!(
        signer_sentence(Some("Ac\nme\u{202E}")),
        "Signed by Ac me. Your answer also covers its updates."
    );
}

/// What:
///     Checks the sentence names the address and port,
///     and UDP when it is UDP.
/// Why:
///     The person must see what was refused before choosing a narrower scope.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('sentence names address and port', () => { ... });
/// ```
#[test]
fn sentence_names_address_and_port_for_tcp_and_udp() {
    // What: Parse a TCP question and build its sentence.
    // Why: TCP stays plain with address and port only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(tcpJson); expect(messageSentence(q.connection)).toBe('was stopped from reaching 20.42.65.92, port 443.');
    // ```
    let tcp_line = r#"{"name":"web.exe","path":"C:\\web.exe","connection":{"protocol":"tcp","port":443,"address":"20.42.65.92"}}"#;
    let tcp = parse_line(tcp_line).expect("tcp question parses");
    assert_eq!(
        message_sentence(&tcp.connection),
        "was stopped from reaching 20.42.65.92, port 443."
    );
    // What: Parse a UDP question and build its sentence.
    // Why: UDP is named because the protocol changes the rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(udpJson); expect(messageSentence(q.connection)).toBe('was stopped from reaching 2001:db8::1, port 5353 (UDP).');
    // ```
    let udp_line = r#"{"name":"dns.exe","path":"C:\\dns.exe","connection":{"protocol":"udp","port":5353,"address":"2001:db8::1"}}"#;
    let udp = parse_line(udp_line).expect("udp question parses");
    assert_eq!(
        message_sentence(&udp.connection),
        "was stopped from reaching 2001:db8::1, port 5353 (UDP)."
    );
}

/// What:
///     Checks that a long IPv6 address appears whole in the sentence.
/// Why:
///     The window layout must not cut the address the person is deciding about.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('long ipv6 appears whole', () => { ... });
/// ```
#[test]
fn long_ipv6_address_appears_whole_in_the_sentence() {
    // What: Parse a question with the longest common IPv6 text.
    // Why: The full address must reach the display string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(ipv6Json); expect(messageSentence(q.connection)).toContain(address);
    // ```
    let address = "2001:0db8:85a3:0000:0000:8a2e:0370:7334";
    let line = format!(
        r#"{{"name":"web.exe","path":"C:\\web.exe","connection":{{"protocol":"tcp","port":443,"address":"{address}"}}}}"#
    );
    let question = parse_line(&line).expect("ipv6 question parses");
    assert!(message_sentence(&question.connection).contains(address));
}

/// What:
///     Checks that a long path keeps its drive,
///     first folders and its file name.
/// Why:
///     The end of a long path names the program and must not be cut off.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('long path shortened in middle', () => { ... });
/// ```
#[test]
fn long_path_is_shortened_in_the_middle_keeping_both_ends() {
    // What: Build a path much longer than four displayed lines.
    // Why: The shortened result must keep the start and the last folder and file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = displayPath(longPath);
    // ```
    let long_path = r"C:\Users\Tester\AppData\Local\Microsoft\Windows\INetCache\VeryLongFolderNameOne\VeryLongFolderNameTwo\VeryLongFolderNameThree\Programs\ExampleVendor\binary.exe";
    let shown = display_path(long_path);
    assert!(shown.chars().count() < long_path.chars().count());
    assert!(shown.starts_with(r"C:\Users"));
    assert!(shown.ends_with(r"ExampleVendor\binary.exe"));
    assert!(shown.contains("..."));
    // What: Cleaning still removes hostile control characters from the path.
    // Why: Shortening must not reopen a layout injection through a long path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(displayPath('C:\\a\nb')).toBe('C:\\a b');
    // ```
    assert_eq!(display_path("C:\\a\nb"), "C:\\a b");
}

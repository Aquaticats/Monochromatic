// Tests for the two-form file format, flag policy, and BOM stripping.

use super::parse_patterns;
use super::significant_line_pattern;
use super::strip_bom;
use crate::rule::frx::LoadError;
use forbidden_regex::RegexSet;

#[test]
fn literal_line_is_escaped() {
    // A short bare literal is escaped (the dot becomes a literal byte) and gated
    // behind word boundaries so it matches whole tokens, not substrings of longer
    // runs.
    let patterns = parse_patterns("a.b").expect("one literal");
    assert_eq!(patterns, vec!["\\ba\\.b\\b".to_string()]);
    assert_eq!(
        significant_line_pattern("a.b", 0).expect("classified literal"),
        "\\ba\\.b\\b",
    );
}

#[test]
fn regex_line_passes_body_and_drops_noop_flags() {
    // `m` and `x` are no-ops (the engine is always multiline and verbose), so the
    // body is passed through unchanged with the flags dropped.
    let patterns = parse_patterns("/foo[0-9]/mx").expect("regex with noop flags");
    assert_eq!(patterns, vec!["foo[0-9]".to_string()]);

    let plain = parse_patterns("/bar/").expect("regex no flags");
    assert_eq!(plain, vec!["bar".to_string()]);
}

#[test]
fn bad_flag_fails_closed_with_index() {
    // First rule good, second carries an unsupported `i`, so index 1 hard-errors.
    let err = parse_patterns("/good/\n/other/i").expect_err("bad flag");
    assert_eq!(
        err,
        LoadError::UnsupportedFlag {
            index: 1,
            flag: 'i'
        }
    );

    // `m`/`x` before a bad letter still report the first offender.
    let mixed = parse_patterns("/p/mxs").expect_err("bad flag after noops");
    assert_eq!(
        mixed,
        LoadError::UnsupportedFlag {
            index: 0,
            flag: 's'
        }
    );
}

#[test]
fn uppercase_flag_fails_closed_instead_of_becoming_a_literal() {
    // A capital flag is still a flags slot, so it must fail load rather than
    // silently scanning for the literal `/foo/I`.
    let err = parse_patterns("/foo/I").expect_err("uppercase flag");
    assert_eq!(
        err,
        LoadError::UnsupportedFlag {
            index: 0,
            flag: 'I'
        }
    );
    let tail = parse_patterns("==> qqq-tail <==\n/foo/I\n").expect_err("tail uppercase flag");
    assert_eq!(
        tail,
        LoadError::UnsupportedFlag {
            index: 0,
            flag: 'I'
        }
    );
}

#[test]
fn blanks_and_comments_are_skipped() {
    // The surviving literal is eight bytes, so boundary gating does not apply and
    // this stays a test of skip behavior alone.
    let patterns = parse_patterns("# comment\n\n  \nsurvivor").expect("one rule");
    assert_eq!(patterns, vec!["survivor".to_string()]);
}

#[test]
fn empty_or_comment_only_source_is_no_rules() {
    assert_eq!(parse_patterns("").expect_err("empty"), LoadError::NoRules);
    assert_eq!(
        parse_patterns("# only a comment\n\n").expect_err("comment only"),
        LoadError::NoRules,
    );
}

#[test]
fn leading_bom_is_stripped() {
    // A BOM before the first rule must not become part of it. The literal is eight
    // bytes so boundary gating does not obscure the BOM-strip assertion.
    let patterns = parse_patterns("\u{FEFF}abcdefgh").expect("bom rule");
    assert_eq!(patterns, vec!["abcdefgh".to_string()]);

    assert_eq!(strip_bom("plain"), "plain");
    assert_eq!(strip_bom("\u{FEFF}x"), "x");
    // A BOM followed only by a comment still yields no rules.
    assert_eq!(
        parse_patterns("\u{FEFF}# c").expect_err("bom comment"),
        LoadError::NoRules
    );
}

#[test]
fn slashed_line_with_nonflag_trailer_is_literal() {
    // Trailing `9` is not an ASCII-letter flag run, so the whole line is a
    // literal, not the regex body `x`.
    let patterns = parse_patterns("/x/9").expect("literal");
    assert_eq!(patterns.len(), 1);
    assert_ne!(patterns[0], "x");
    let set = RegexSet::new(&patterns).expect("compile");
    assert!(set.is_match(b"/x/9"));
}

#[test]
fn strict_header_first_line_autodetects_tail_format() {
    // A strict header on the first significant line routes the whole file through
    // the tail-format parser: the single-line regex body passes through unchanged.
    let patterns = parse_patterns("==> qqq-e2e <==\n/foo[0-9]/\n").expect("tail parsed");
    assert_eq!(patterns, vec!["foo[0-9]".to_string()]);
}

#[test]
fn bom_then_header_is_tail_format() {
    // The BOM is stripped before autodetection, so a BOM directly before the first
    // header still selects the tail-format path. The literal is eight bytes, so no
    // boundary gating obscures the assertion.
    let patterns = parse_patterns("\u{FEFF}==> qqq-bom <==\nabcdefgh\n").expect("bom tail");
    assert_eq!(patterns, vec!["abcdefgh".to_string()]);
}

#[test]
fn legacy_first_line_starting_with_equals_routes_to_legacy() {
    // A first line starting with `=` is not a strict header, so the whole file
    // parses byte-for-byte as legacy: two lines yield two literal rules.
    let patterns = parse_patterns("=legacy-literal\nother-legacy\n").expect("legacy routed");
    assert_eq!(patterns.len(), 2);
    let set = RegexSet::new(&patterns).expect("compile legacy");
    assert!(set.is_match(b"x =legacy-literal y"));
    assert!(set.is_match(b"z other-legacy w"));
}

#[test]
fn tail_format_multiple_sections_parse_in_file_order() {
    // A multi-section tail file parses end-to-end through the public entry: the
    // first section's single-line regex and the second's bare literal both survive
    // in file order, projected to the unchanged `Vec<String>` shape.
    let patterns = parse_patterns("==> qqq-first <==\n/foo[0-9]/\n==> qqq-second <==\nabcdefgh\n")
        .expect("two tail sections");
    assert_eq!(
        patterns,
        vec!["foo[0-9]".to_string(), "abcdefgh".to_string()]
    );
}

#[test]
fn tail_format_duplicate_name_fails_closed_end_to_end() {
    // Name uniqueness is enforced over the whole loaded input at the public entry.
    let err = parse_patterns("==> qqq-same <==\naaaa\n==> qqq-same <==\nbbbb\n")
        .expect_err("duplicate name through public entry");
    assert_eq!(
        err,
        LoadError::DuplicateName {
            first_line: 1,
            line: 3
        }
    );
}

#[test]
fn source_format_matches_the_autodetection_parse_rules_uses() {
    use super::{
        SourceFormat,
        source_format,
        strip_source_bom,
    };
    assert_eq!(source_format(""), SourceFormat::Empty);
    assert_eq!(
        source_format("# only a comment\n\n   \n"),
        SourceFormat::Empty
    );
    assert_eq!(
        source_format("# header\n==> qqq-a <==\nAAAA_LONG_ENOUGH\n"),
        SourceFormat::Tail
    );
    assert_eq!(source_format("AAAA_LONG_ENOUGH\n"), SourceFormat::Legacy);
    // The decision is made on the first significant line, so a later header does not make a legacy source tail.
    assert_eq!(
        source_format("AAAA_LONG_ENOUGH\n==> qqq-a <==\n"),
        SourceFormat::Legacy
    );
    // A near-header is not a strict header, so it does not select the tail path either.
    assert_eq!(
        source_format("==>qqq-a<==\nAAAA_LONG_ENOUGH\n"),
        SourceFormat::Legacy
    );
    // A BOM is stripped before the decision, exactly as parse_rules strips it.
    assert_eq!(
        source_format("\u{feff}==> qqq-a <==\nAAAA_LONG_ENOUGH\n"),
        SourceFormat::Tail
    );
    assert_eq!(strip_source_bom("\u{feff}abc"), "abc");
    assert_eq!(strip_source_bom("abc"), "abc");
}

// The engine is always verbose,
// so each of these spaces would be skipped and the rule would not be the one written.
#[test]
fn a_plain_space_in_a_slashed_line_fails_closed() {
    for source in [
        "/foo bar/",
        "/ foo/",
        "/foo /",
        "/foo  bar/",
        "/foo ?bar/",
        // An escaped backslash, then a plain space
        "/foo\\\\ bar/",
        // A space after a class has closed
        "/[ab] cd/",
        "/[] ] cd/",
        // An escaped or bracketed `&` is a byte to match, not an operator
        "/R \\& D/",
        "/[&] x/",
        "  /foo bar/  ",
        "/foo bar/mx",
    ] {
        // `expect_err(source)` fails the test with the source that loaded
        let err = parse_patterns(source).expect_err(source);
        assert_eq!(
            err,
            LoadError::PlainSpace {
                line: 1
            },
            "{source}"
        );
    }
}

// The line is the line of the source file, in both formats and behind a byte order mark.
#[test]
fn a_plain_space_is_reported_at_its_source_line() {
    let legacy = parse_patterns("# comment\n\nliteral with spaces stays\n/foo bar/\n")
        .expect_err("legacy line 4");
    assert_eq!(
        legacy,
        LoadError::PlainSpace {
            line: 4
        }
    );
    let tail = parse_patterns(concat!(
        "\u{FEFF}# comment\n",
        "==> qqq-a <==\n",
        "/ok[ ]here/\n",
        "\n",
        "==> qqq-b <==\n",
        "# note\n",
        "\n",
        "/foo bar/\n",
    ))
    .expect_err("tail line 8");
    assert_eq!(
        tail,
        LoadError::PlainSpace {
            line: 8
        }
    );
}

#[test]
fn an_unsupported_flag_is_reported_before_a_plain_space() {
    let err = parse_patterns("/foo bar/i").expect_err("both faults");
    assert_eq!(
        err,
        LoadError::UnsupportedFlag {
            index: 0,
            flag: 'i'
        }
    );
}

// The ways to write a space to match,
// the spaces around the set operators that the README writes for reading,
// and lines that are not slashed rules at all:
// each row is a source, a line it matches and a line it does not.
#[test]
fn written_spaces_and_spaces_around_a_set_operator_load_and_match() {
    let rows: [(&str, &[u8], &[u8]); 9] = [
        ("/foo[ ]bar/", b"a foo bar b", b"foobar"),
        ("/foo\\ bar/", b"foo bar", b"foobar"),
        ("/foo[^ ]bar/", b"foo-bar", b"foo bar"),
        ("/foo[] ]bar/", b"foo bar", b"foobar"),
        ("/foo[\\] ]bar/", b"foo]bar", b"foobar"),
        (
            "/(?:key_[0-9]{5}) & ~(key_00000)/",
            b"key_12345",
            b"key_00000",
        ),
        ("/(?:ab) | (?:cd)/", b"xcdx", b"xadx"),
        // A bare line is a literal, its spaces escaped by the loader
        ("foo bar baz", b"a foo bar baz", b"foobarbaz"),
        // More than letters after the last slash: a literal that holds slashes
        ("/a b/9", b"/a b/9", b"/ab/9"),
    ];
    for (source, matching, other) in rows {
        let patterns = parse_patterns(source).expect(source);
        let set = RegexSet::new(&patterns).expect(source);
        assert!(set.is_match(matching), "{source} must match");
        assert!(!set.is_match(other), "{source} must not match");
    }
}

// A verbatim pattern of several lines is laid out for reading,
// so its spaces stay skipped and allowed.
#[test]
fn a_verbatim_pattern_of_several_lines_keeps_its_spaces() {
    let patterns = parse_patterns("==> qqq-spaced <==\nalpha [0-9]\nbe ta\n")
        .expect("spaces in a verbatim body");
    let set = RegexSet::new(&patterns).expect("compile");
    assert!(set.is_match(b"alpha7beta"), "{}", patterns[0]);
}

// A raw tab is skipped like a space.
#[test]
fn a_raw_tab_in_a_slashed_line_fails_closed() {
    for source in [
        "/foo\tbar/",
        "/\tfoo/",
        "/foo\t?bar/",
        // An escaped backslash, then a raw tab
        "/foo\\\\\tbar/",
        "/[ab]\tcd/",
        "/foo\tbar/mx",
    ] {
        let err = parse_patterns(source).expect_err(source);
        assert_eq!(
            err,
            LoadError::PlainTab {
                line: 1
            },
            "{source:?}"
        );
    }
    let tail = parse_patterns("==> qqq-a <==\n# note\n/foo\tbar/\n").expect_err("tail line 3");
    assert_eq!(
        tail,
        LoadError::PlainTab {
            line: 3
        }
    );
}

// The ways to write a tab to match, and the tabs that lay out a set operator.
#[test]
fn written_tabs_and_tabs_around_a_set_operator_load_and_match() {
    let rows: [(&str, &[u8], &[u8]); 4] = [
        ("/foo\\tbar/", b"foo\tbar", b"foobar"),
        ("/foo\\\tbar/", b"foo\tbar", b"foobar"),
        ("/foo[\t]bar/", b"foo\tbar", b"foobar"),
        ("/(?:ab)\t|\t(?:cd)/", b"xcdx", b"xadx"),
    ];
    for (source, matching, other) in rows {
        let patterns = parse_patterns(source).expect(source);
        let set = RegexSet::new(&patterns).expect(source);
        assert!(set.is_match(matching), "{source:?} must match");
        assert!(!set.is_match(other), "{source:?} must not match");
    }
}

// With text after its last slash a line is a literal,
// so a comment there switches the pattern off.
#[test]
fn a_comment_after_the_closing_slash_fails_closed() {
    for source in [
        "/x/ # note",
        "/x/m # note",
        "/x/\t# note",
        "/x/  #note",
        "/x/ #",
        // A comment that holds a slash leaves its last word where the flags go
        "/x/ # see a/b",
        "/x/ # and/or",
        "/x/ # see https://example.invalid/page",
        // Or it ends in a slash, and the whole line has the shape of a pattern
        "/x/ # see https://example.invalid/",
        "/x/ # a/x",
    ] {
        let err = parse_patterns(source).expect_err(source);
        assert_eq!(
            err,
            LoadError::CommentAfterPattern {
                line: 1
            },
            "{source:?}"
        );
    }
    let tail = parse_patterns("==> qqq-a <==\n/ok/\n==> qqq-b <==\n# own line\n/x/ # note\n")
        .expect_err("tail line 5");
    assert_eq!(
        tail,
        LoadError::CommentAfterPattern {
            line: 5
        }
    );
}

// A `#` that touches the slash, a comment marker that opens a line,
// a slash and `#` inside a class and a line that opens no pattern are all left as they were.
#[test]
fn lines_that_are_not_a_commented_pattern_keep_loading() {
    let rows: [(&str, &[u8]); 4] = [
        ("/docs/#install", b"see /docs/#install"),
        ("// #region", b"// #region"),
        ("path/ # note", b"path/ # note"),
        ("/a[/ #]b/", b"xa#bx"),
    ];
    for (source, matching) in rows {
        let patterns = parse_patterns(source).expect(source);
        let set = RegexSet::new(&patterns).expect(source);
        assert!(set.is_match(matching), "{source:?} must match");
    }
}

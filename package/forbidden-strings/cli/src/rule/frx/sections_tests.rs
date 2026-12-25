// Tests for the tail-format sectioned parser: header grammar, body classification,
// autodetection, and the fail-closed near-header/duplicate/empty/pre-header rules.

use super::{
    detect_tail_format,
    parse_sections,
};
use crate::rule::frx::LoadError;
use forbidden_regex::RegexSet;

#[test]
fn single_line_bare_literal_section_is_boundary_gated_and_named() {
    // One significant line classifies by the incumbent two-form rule; a short bare
    // literal is escaped and word-boundary gated, and the section name is retained.
    let rules = parse_sections("==> qqq-token <==\nabc").expect("one literal rule");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name.as_deref(), Some("qqq-token"));
    assert_eq!(rules[0].pattern, "\\babc\\b");
}

#[test]
fn single_line_regex_section_passes_body_and_retains_name() {
    // A single `/PATTERN/FLAGS` line keeps the incumbent regex form: the body passes
    // through, `m`/`x` drop as no-ops, and the section name is retained.
    let rules = parse_sections("==> qqq-re <==\n/foo[0-9]/mx").expect("one regex rule");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name.as_deref(), Some("qqq-re"));
    assert_eq!(rules[0].pattern, "foo[0-9]");
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile regex");
    assert!(set.is_match(b"foo7"));
}

#[test]
fn multi_line_section_with_first_column_comments_compiles_and_matches() {
    // More than one significant line makes the whole body one verbatim pattern; the
    // always-verbose engine consumes the first-column `#` comments and joins the
    // significant lines into one concatenated regex.
    let text = concat!(
        "==> qqq-multi <==\n",
        "# the alpha marker\n",
        "alpha\n",
        "# then a trailing digit\n",
        "[0-9]\n",
    );
    let rules = parse_sections(text).expect("multi-line section");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name.as_deref(), Some("qqq-multi"));
    // The comments survive verbatim in the handed-over pattern.
    assert!(
        rules[0].pattern.contains("# the alpha marker"),
        "{}",
        rules[0].pattern
    );
    assert!(
        rules[0].pattern.contains("# then a trailing digit"),
        "{}",
        rules[0].pattern
    );
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile multi-line");
    assert!(set.is_match(b"see alpha5 here"));
    assert!(!set.is_match(b"see alpha here"));
    assert!(!set.is_match(b"see beta5 here"));
}

#[test]
fn reshape_convention_matches_header_text_through_regexset() {
    // A body line that must match tail-header text reshapes its first byte with a
    // character class, so `[=]=>` stays body (not a header) yet matches `==>`; the
    // second significant line keeps the body in the verbatim regex path.
    let text = concat!(
        "==> qqq-reshape <==\n",
        "# reshaped so this stays body, not a header\n",
        "[=]=>foo\n",
        "# a trailing digit keeps this a multi-line verbatim body\n",
        "[0-9]\n",
    );
    let rules = parse_sections(text).expect("reshape section");
    assert_eq!(rules.len(), 1);
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile reshape");
    assert!(
        set.is_match(b"prefix ==>foo7 suffix"),
        "{}",
        rules[0].pattern
    );
    assert!(
        !set.is_match(b"prefix ==>foobar suffix"),
        "{}",
        rules[0].pattern
    );
}

#[test]
fn out_of_alphabet_arrow_lines_fail_closed_as_near_headers() {
    // Maintainer ruling 2026-07-20: any line whose trimmed form starts with `==>`
    // and is not exactly a strict header fails closed, including out-of-alphabet
    // middles (uppercase, a slash) an earlier draft absorbed as content.
    let upper = parse_sections("==> qqq-carve <==\ncontent-a\n==> Upper9 <==\n")
        .expect_err("uppercase middle is a near-header");
    assert_eq!(
        upper,
        LoadError::NearHeader {
            line: 3
        }
    );
    let slash = parse_sections("==> qqq-carve <==\ncontent-a\n==> path/seg <==\n")
        .expect_err("slash middle is a near-header");
    assert_eq!(
        slash,
        LoadError::NearHeader {
            line: 3
        }
    );
}

#[test]
fn indented_exact_header_fails_closed_as_near_header() {
    // Strictness is judged on the untrimmed full line, so an otherwise-exact
    // header behind indentation is a near-header, never body content.
    let err = parse_sections("==> qqq-outer <==\nbody-line\n  ==> qqq-inner <==\nx\n")
        .expect_err("indented header");
    assert_eq!(
        err,
        LoadError::NearHeader {
            line: 3
        }
    );
}

#[test]
fn arrow_without_space_fails_closed_as_near_header() {
    // A bare `==>` lead without the header's space (a missing-space typo, or
    // genuine arrow content the author forgot to reshape) fails closed.
    let err = parse_sections("==> qqq-outer <==\nbody-line\n==>not-a-header\n")
        .expect_err("no-space arrow");
    assert_eq!(
        err,
        LoadError::NearHeader {
            line: 3
        }
    );
}

#[test]
fn comment_lines_mentioning_header_text_are_unaffected() {
    // A `#`-comment line's trimmed form starts with `#`, not `==>`, so arrow talk
    // inside comments never trips the near-header rule, before or inside sections.
    let text = concat!(
        "# tail writes ==> name <== headers\n",
        "==> qqq-cmt <==\n",
        "# see ==> qqq-cmt <== for this rule\n",
        "content-a\n",
    );
    let rules = parse_sections(text).expect("comment arrows stay comments");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name.as_deref(), Some("qqq-cmt"));
}

#[test]
fn reshape_bytes_in_bare_literal_stay_literal() {
    // In literal context there is no de-reshaping (maintainer ruling 2026-07-20):
    // `[=]` in a bare literal stays the three bytes, matching them and not `==>`.
    let rules = parse_sections("==> qqq-lit <==\n[=]=> marker\n").expect("literal rule");
    assert_eq!(rules.len(), 1);
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile literal");
    assert!(
        set.is_match(b"see [=]=> marker here"),
        "{}",
        rules[0].pattern
    );
    assert!(
        !set.is_match(b"see ==> marker here"),
        "{}",
        rules[0].pattern
    );
}

#[test]
fn near_header_fails_closed_with_line_number() {
    // A within-alphabet name that fails the strict grammar (leading dash) is a
    // mistyped header, reported by line number only, never absorbed as body.
    let err = parse_sections("==> qqq-ok <==\nabcdefgh\n==> -bad <==\nx").expect_err("near header");
    assert_eq!(
        err,
        LoadError::NearHeader {
            line: 3
        }
    );
}

#[test]
fn duplicate_name_fails_closed_with_both_lines() {
    // The same section name twice collides the rule identities the format keeps
    // unique; both declaring line numbers are reported.
    let err = parse_sections("==> qqq-dup <==\naaaa\n==> qqq-dup <==\nbbbb\n")
        .expect_err("duplicate name");
    assert_eq!(
        err,
        LoadError::DuplicateName {
            first_line: 1,
            line: 3
        }
    );
}

#[test]
fn empty_section_fails_closed_with_header_line() {
    // A header whose body carries no significant line fails closed at the header,
    // rather than silently dropping the section.
    let err = parse_sections("==> qqq-empty <==\n\n# only a comment\n\n==> qqq-next <==\nzzzz\n")
        .expect_err("empty section");
    assert_eq!(
        err,
        LoadError::EmptySection {
            line: 1
        }
    );
}

#[test]
fn pre_header_content_fails_closed_with_line_number() {
    // Significant content before the first header cannot escape into a section, so
    // the tail parser fails closed on it defensively.
    let err =
        parse_sections("stray content\n==> qqq-late <==\nbody\n").expect_err("pre-header content");
    assert_eq!(
        err,
        LoadError::PreHeaderContent {
            line: 1
        }
    );
}

#[test]
fn blanks_and_comments_before_first_header_are_ignored() {
    // Leading blank and `#`-comment lines before the first header are insignificant.
    let rules = parse_sections("\n# leading comment\n\n==> qqq-lead <==\nzzzz\n")
        .expect("leading blanks and comments ignored");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].name.as_deref(), Some("qqq-lead"));
}

#[test]
fn trailing_blank_lines_are_insignificant() {
    // Trailing blank lines of a section do not change its single-significant-line
    // classification.
    let rules =
        parse_sections("==> qqq-trail <==\n/foo[0-9]/\n\n\n").expect("trailing blanks trimmed");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].pattern, "foo[0-9]");
}

#[test]
fn section_order_is_file_order_with_deterministic_indices() {
    // Rule order follows file order, so indices are deterministic.
    let rules = parse_sections("==> qqq-a <==\naaaa\n==> qqq-b <==\nbbbb\n==> qqq-c <==\ncccc\n")
        .expect("three sections");
    let names: Vec<Option<&str>> = rules
        .iter()
        .map(|rule| return rule.name.as_deref())
        .collect();
    assert_eq!(names, vec![Some("qqq-a"), Some("qqq-b"), Some("qqq-c")]);
}

#[test]
fn detect_tail_format_selects_the_right_path_both_directions() {
    // A strict header on the first significant line selects tail-format, after any
    // leading blank and comment lines; every other first-line shape stays legacy.
    assert!(detect_tail_format("==> qqq-hdr <==\nbody\n"));
    assert!(detect_tail_format("\n# comment\n\n==> qqq-hdr <==\nbody\n"));
    // A legacy file whose first line starts with `=` is not a strict header.
    assert!(!detect_tail_format("=starts-with-equals\nmore\n"));
    assert!(!detect_tail_format("plain literal\n"));
    // A loose bad-name header on the first line is not strict, so it stays legacy
    // and byte-for-byte identical, rather than becoming a near-header error.
    assert!(!detect_tail_format("==> Bad-Name <==\nbody\n"));
    assert!(!detect_tail_format(""));
}

// The shape met in `forbidden-strings.append.txt`:
// a word appended under a one-line rule without a header of its own,
// which joined both into one pattern that matched neither.
#[test]
fn a_slashed_line_sharing_a_section_body_fails_closed() {
    let err = parse_sections("==> qqq-re <==\n/alpha[0-9]/\nqqq-bare-word\n")
        .expect_err("a slashed line with a word under it");
    assert_eq!(
        err,
        LoadError::SharedSectionPatternLine {
            header_line: 1,
            line: 2
        }
    );
}

// The error names the first slashed line of the body by its own source line,
// behind comments, blank lines and other rules,
// and the header of the section that holds it.
#[test]
fn a_slashed_line_anywhere_in_a_shared_body_is_named_by_its_own_line() {
    let text = concat!(
        "==> qqq-first <==\n",
        "abc\n",
        "==> qqq-second <==\n",
        "# a note\n",
        "bare-word\n",
        "\n",
        "  /alpha/\n",
        "/beta/\n",
    );
    let err = parse_sections(text).expect_err("slashed lines under a word");
    assert_eq!(
        err,
        LoadError::SharedSectionPatternLine {
            header_line: 3,
            line: 7
        }
    );
}

// The flag run does not change the shape of the line,
// so a letter the loader rejects elsewhere does not let the line be read past here.
#[test]
fn a_slashed_line_in_a_shared_body_is_refused_whatever_its_flags_are() {
    for flags in ["", "m", "x", "mx", "i"] {
        // `format!` builds the fixture with the flags of this turn after the closing slash
        let text = format!("==> qqq-flags <==\nbare-word\n/alpha/{flags}\n");
        let err = parse_sections(&text).expect_err("slashed line under a word");
        assert_eq!(
            err,
            LoadError::SharedSectionPatternLine {
                header_line: 1,
                line: 3
            },
            "flags {flags:?}"
        );
    }
}

// What a wanted verbatim pattern may still hold:
// comment lines that show a slashed rule,
// a leading slash written as `[/]` or `\/`,
// a leading slash with no second one,
// a line whose last slash is followed by more than letters,
// and a trailing slash.
#[test]
fn lines_that_only_resemble_a_slashed_rule_stay_in_a_verbatim_body() {
    let text = concat!(
        "==> qqq-verbatim <==\n",
        "# /commented/\n",
        "[/]usr\n",
        "\\/opt\n",
        "/srv\n",
        "/x/[0-9]\n",
        "end/\n",
    );
    let rules = parse_sections(text).expect("a verbatim body with slashes");
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile verbatim");
    assert!(
        set.is_match(b"see /usr/opt/srv/x/7end/ here"),
        "{}",
        rules[0].pattern
    );
}

// Comments do not count as lines of the body,
// so one slashed line among comments that look like rules stays a one-line rule.
#[test]
fn a_slashed_line_among_comments_stays_a_one_line_rule() {
    let rules = parse_sections("==> qqq-one <==\n# /was/\n  # /and-was/\n/alpha/\n")
        .expect("one rule among comments");
    assert_eq!(rules[0].pattern, "alpha");
}

/// Repeats in each large fixture of the speed control:
/// enough that a walk whose time grows with the square of its input would run for many minutes.
const LARGE_REPEATS: usize = 200_000;

/// Far above one pass over the fixtures in a debug build,
/// and far below what a quadratic walk over them needs.
const LARGE_TEXT_BOUND: std::time::Duration = std::time::Duration::from_secs(20);

// Each check walks its input once:
// the body of many lines,
// plain up to the class on its last line,
// the one long pattern with classes and spaced set operators,
// and one long literal line of slashes, which is searched for a comment.
// Parsing alone is timed,
// nothing is compiled.
#[test]
fn a_large_rule_text_is_checked_in_one_pass() {
    // `.repeat` writes the piece that many times into one owned string
    let text = format!(
        "==> qqq-tall <==\n{}[0-9]\n==> qqq-wide <==\n/{}(?:a)/\n==> qqq-slashes <==\n/{}1\n",
        "abcdefgh\n".repeat(LARGE_REPEATS),
        "[ ] | ".repeat(LARGE_REPEATS),
        "ab/".repeat(LARGE_REPEATS),
    );
    let began = std::time::Instant::now();
    let rules = parse_sections(&text).expect("large rules parse");
    let took = began.elapsed();
    assert_eq!(rules.len(), 3);
    assert!(took < LARGE_TEXT_BOUND, "parsing took {took:?}");
}

// Words appended under one heading would be joined into one word that nobody wrote.
#[test]
fn several_lines_of_plain_text_under_one_heading_fail_closed() {
    let err =
        parse_sections("==> qqq-words <==\nfirst-word\nsecond word\n").expect_err("two words");
    assert_eq!(
        err,
        LoadError::PlainTextLines {
            header_line: 1,
            line: 3
        }
    );
    // The line named is the second that counts, behind comments and blank lines, in a later section;
    // none of `-`, `/`, `#` after the first column, `_`, `:` or `@` does anything in a pattern
    let text = concat!(
        "==> qqq-first <==\n",
        "abc\n",
        "==> qqq-second <==\n",
        "# a note with (a group)\n",
        "a/b-c_d:e@f\n",
        "\n",
        "  # another [note]\n",
        "g #h\n",
        "third\n",
    );
    let later = parse_sections(text).expect_err("words in a later section");
    assert_eq!(
        later,
        LoadError::PlainTextLines {
            header_line: 3,
            line: 8
        }
    );
}

// One character that means something to the engine, other than `.`, makes the body a pattern somebody wrote.
#[test]
fn a_pattern_of_several_lines_with_any_engine_syntax_stays_verbatim() {
    for line in [
        "(?:alpha)",
        "alpha)",
        "[0-9]",
        "0-9]",
        "a{2}",
        "2}",
        "^alpha",
        "alpha$",
        "al\\.pha",
        "a*",
        "a+",
        "colou?r",
        "a | b",
        "a & b",
        "~x",
    ] {
        let text = format!("==> qqq-pattern <==\n{line}\nbeta\n");
        let rules = parse_sections(&text).expect(line);
        assert_eq!(rules[0].pattern, format!("{line}\nbeta"), "{line}");
    }
}

// The way the README gives to write one long literal over two lines.
#[test]
fn a_long_literal_over_two_lines_with_a_group_loads_and_matches() {
    let rules = parse_sections("==> qqq-long <==\n(?:the-first-half[ ]of-it)\nand-the-second\\.\n")
        .expect("a group and an escape");
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile long literal");
    assert!(set.is_match(b"x the-first-half of-itand-the-second. y"));
    assert!(!set.is_match(b"x the-first-half of-it y"));
}

// A `.` stands in every domain name, mail address and IP address,
// so it does not make a body a pattern:
// joined under one heading they would match nothing.
#[test]
fn addresses_joined_under_one_heading_fail_closed() {
    let cases = [
        (
            "domain names",
            "first.example.invalid",
            "second.example.invalid",
        ),
        ("mail address", "qqq-secret-word", "someone@example.invalid"),
        ("IP address", "192.0.2.17", "qqq-secret-word"),
        // A lone `.` as any byte is refused too; a group around one line says that a pattern is meant
        ("any byte", "al.ha", "beta"),
    ];
    for (kind, first, second) in cases {
        let text = format!("==> qqq-a <==\n{first}\n{second}\n");
        let err = parse_sections(&text).expect_err(kind);
        assert_eq!(
            err,
            LoadError::PlainTextLines {
                header_line: 1,
                line: 3
            },
            "{kind}"
        );
    }
}

// `*` and `+` still mark a body as a pattern, so it is not taken for words.
// The engine has neither, and refuses the pattern itself naming the bounded repetition to write, which loads.
#[test]
fn a_body_with_a_star_or_a_plus_is_left_to_the_engine() {
    for (line, reason) in [
        ("alpha.*", "'*' is unsupported"),
        ("alpha.+", "'+' is unsupported"),
    ] {
        let text = format!("==> qqq-a <==\n{line}\nbeta\n");
        let rules = parse_sections(&text).expect(line);
        assert_eq!(rules[0].pattern, format!("{line}\nbeta"), "{line}");
        let refused = RegexSet::new(std::slice::from_ref(&rules[0].pattern))
            .expect_err("the engine has no unbounded repetition")
            .to_string();
        assert!(refused.contains(reason), "{line}: {refused}");
    }
    let rules = parse_sections("==> qqq-a <==\nalpha.{0,8}\nbeta\n").expect("bounded repetition");
    let set = RegexSet::new(std::slice::from_ref(&rules[0].pattern)).expect("compile bounded");
    assert!(set.is_match(b"alpha-x-beta"));
}

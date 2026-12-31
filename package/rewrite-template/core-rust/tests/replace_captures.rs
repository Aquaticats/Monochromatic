//! Exercise the compiled replacement through the same public interface both programs use.

use monochromatic_empty_home as _;

use monochromatic_rewrite_template::{
    Template,
    validate_capture_names,
};
use regex::Regex;

#[test]
fn index_zero_is_the_whole_match_and_named_groups_get_numbers_too() {
    let pattern = Regex::new(r"(?<animal>cat) eats (fish)").expect("valid Rust pattern");
    let captures = pattern
        .captures("My cat eats fish today")
        .expect("matching input");
    let template = Template::compile(
        "${match[0]} | ${animal}=${match[1]} | ${match[2]} | ${match[0].length}",
        &pattern,
    )
    .expect("valid replacement");
    assert_eq!(
        template.expand(&captures),
        "cat eats fish | cat=cat | fish | 13"
    );
}

#[test]
fn length_counts_utf16_code_units_and_absent_groups_are_empty() {
    let pattern = Regex::new("^(?<prefix>pre)?(?<word>.*)$").expect("valid Rust pattern");
    let template = Template::compile(
        "<${prefix}>${prefix.length}/${word.length}:${match[2].length}",
        &pattern,
    )
    .expect("valid replacement");
    for (text, expected) in [
        ("", "<>0/0:0"),
        ("precat", "<pre>3/3:3"),
        ("é", "<>0/1:1"),
        ("e\u{301}", "<>0/2:2"),
        ("🐈", "<>0/2:2"),
        ("👩‍💻", "<>0/5:5"),
    ] {
        assert_eq!(
            template.expand(&pattern.captures(text).expect("matching input")),
            expected
        );
    }
}

#[test]
fn literals_and_captured_dollars_are_never_evaluated() {
    let pattern = Regex::new("(?<text>.+)").expect("valid Rust pattern");
    let captures = pattern
        .captures("${other} $$ `'\\\"")
        .expect("matching input");
    for (source, expected) in [
        ("", ""),
        ("🐈", "🐈"),
        ("$$", "$"),
        ("$ $! $", "$ $! $"),
        ("$${HOME} $$1", "${HOME} $1"),
        ("$$${text}x", "$${other} $$ `'\\\"x"),
    ] {
        assert_eq!(
            Template::compile(source, &pattern)
                .expect("valid replacement")
                .expand(&captures),
            expected
        );
    }
}

#[test]
fn unicode_and_contextual_names_are_valid() {
    let pattern = Regex::new("(?<猫>c)(?<_n2>a)(?<async>t)").expect("valid Rust pattern");
    let template = Template::compile("${猫}${_n2}${async}", &pattern).expect("valid replacement");
    assert_eq!(
        template.expand(&pattern.captures("cat").expect("matching input")),
        "cat"
    );
}

#[test]
fn invalid_names_are_rejected_even_when_the_template_does_not_use_them() {
    // These are all legal in Rust regex. The two punctuation cases would otherwise
    // silently change the meaning of a working template during the syntax change.
    for name in [
        "meow.length",
        "match[1]",
        "a²",
        "class",
        "null",
        "await",
        "interface",
        "arguments",
        "eval",
    ] {
        let pattern = Regex::new(&format!("(?<{name}>.)")).expect("valid Rust pattern");
        let error = validate_capture_names(&pattern).expect_err("invalid JavaScript name");
        assert!(
            error.contains(name) && error.contains("JavaScript identifier"),
            "{error}"
        );
        assert_eq!(
            Template::compile("literal", &pattern).expect_err("invalid replacement"),
            error
        );
    }
}

#[test]
fn unsupported_or_malformed_expressions_fail_when_the_rule_is_read() {
    let pattern = Regex::new("(?<meow>.)").expect("valid Rust pattern");
    for invalid in [
        "$1",
        "$meow",
        "${1}",
        "${len:meow}",
        "${}",
        "${meow",
        "${meow.unknown}",
        "${meow.length.length}",
        "${meow[1]}",
        "${meow + 1}",
        "${${meow}}",
        "${match[]}",
        "${match[01]}",
        "${match[+1]}",
        "${match[-1]}",
        "${match[1.0]}",
        "${match[0][0]}",
        "${match[1] .length}",
        "${match[1]\n}",
        "${[meow]}",
        "${[...meow].length}",
        "${[...new Intl.Segmenter().segment(meow)].length}",
        "${meow; echo other}",
        "${../meow}",
        "${'meow'}",
    ] {
        assert!(Template::compile(invalid, &pattern).is_err(), "{invalid}");
    }
}

#[test]
fn unknown_references_and_overflow_cannot_be_mistaken_for_absent_groups() {
    let pattern = Regex::new("(?<meow>.)").expect("valid Rust pattern");
    let overflow = format!("${{match[{}0]}}", usize::MAX);
    for invalid in [
        "${missing}",
        "${missing.length}",
        "${match[2]}",
        "${match[2].length}",
        &overflow,
    ] {
        let error = Template::compile(invalid, &pattern).expect_err("invalid replacement");
        assert!(error.contains("does not exist"), "{invalid}: {error}");
    }
}

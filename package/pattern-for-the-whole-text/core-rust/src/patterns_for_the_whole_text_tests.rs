//! What:
//! What a pattern fits,
//! and which patterns are refused.
//! Why:
//! Every decision about a secret comes down to one of these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('patterns for the whole text', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test reads patterns and asks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Pattern, PatternProblem } from './patterns_for_the_whole_text.ts';
/// ```
use super::{
    Kind,
    Pattern,
    PatternProblem,
    any_fits,
};

/// What:
/// A pattern that is known to be good.
/// Why:
/// It keeps the tests short.
/// The home folder has a dot in it on purpose.
fn read(
    written: &str,
    kind: Kind,
) -> Pattern {
    return Pattern::read(written, kind, "/home/a.b").expect("this pattern is allowed");
}

/// What:
/// The reason for refusing a pattern.
/// Why:
/// The tests compare it with the expected one.
fn refused(
    written: &str,
    kind: Kind,
) -> PatternProblem {
    return Pattern::read(written, kind, "/home/a.b").expect_err("this pattern is refused");
}

/// A name that only contains the right one does not fit,
/// and neither does one with a line break at the end.
#[test]
fn only_the_whole_name_fits() {
    let pattern = read("api[.]github[.]com", Kind::Site);
    assert!(pattern.fits("api.github.com"));
    for name in [
        "api.github.com.thief.example",
        "xapi.github.com",
        "apixgithub.com",
        "api.github.com\n",
        "",
    ] {
        assert!(!pattern.fits(name), "{name:?}");
    }
}

/// With several choices,
/// each of them is held to the whole text.
/// Without the brackets around them,
/// the first would fit every longer name.
#[test]
fn every_choice_is_held_to_the_whole_text() {
    let pattern = read("api[.]github[.]com|uploads[.]github[.]com", Kind::Site);
    assert!(pattern.fits("uploads.github.com"));
    assert!(!pattern.fits("api.github.com.thief.example"));
    assert!(!pattern.fits("x.uploads.github.com"));
}

/// Capital letters do not matter for sites and headers,
/// and do matter for programs and fields.
#[test]
fn capital_letters_count_where_they_should() {
    assert!(read("api[.]github[.]com", Kind::Site).fits("API.GitHub.com"));
    assert!(read("authorization", Kind::Header).fits("Authorization"));
    assert!(!read("/usr/bin/psql", Kind::Program).fits("/usr/bin/PSQL"));
    assert!(!read("key", Kind::Field).fits("KEY"));
}

/// The home folder stands for itself,
/// also with a dot in its name,
/// and only at the start of a program.
#[test]
fn the_home_folder_is_no_pattern() {
    let pattern = read("~/bin/tool", Kind::Program);
    assert!(pattern.fits("/home/a.b/bin/tool"));
    assert!(!pattern.fits("/home/axb/bin/tool"));
    assert_eq!(pattern.written(), "~/bin/tool");
    assert!(read("~x", Kind::Field).fits("~x"));
}

/// A program without its full path is refused.
#[test]
fn a_program_needs_its_full_path() {
    for written in ["psql", "bin/psql", "~other/psql", "(/usr/bin/psql)"] {
        assert_eq!(
            refused(written, Kind::Program),
            PatternProblem::NoFullPath,
            "{written}"
        );
    }
}

/// A dot that stands for any character is refused everywhere,
/// also inside of brackets.
/// A dot that stands for itself is fine.
#[test]
fn a_bare_dot_is_refused() {
    for written in ["api.github.com", ".*", "(?:a|(?:b.c))", "x{2}."] {
        assert_eq!(
            refused(written, Kind::Field),
            PatternProblem::BareDot,
            "{written}"
        );
    }
    assert!(read("a[.]b\\.c", Kind::Field).fits("a.b.c"));
}

/// A site that a stranger could register is refused only for sites.
#[test]
fn strangers_only_matter_for_sites() {
    assert_eq!(
        refused("[^.]+[.]com", Kind::Site),
        PatternProblem::StrangersCouldMatch
    );
    assert!(read("[^.]+[.]com", Kind::Field).fits("a.com"));
}

/// Text that is no regex is refused,
/// and so are brackets meant to break out of the ones around the pattern.
#[test]
fn brackets_cannot_break_out() {
    for written in ["a)|(?:b", "(", "a(?x) # comment", "[z-a]"] {
        let problem = Pattern::read(written, Kind::Field, "/home/a.b");
        let harmless: bool = match problem {
            Ok(pattern) => !pattern.fits("a and more"),
            Err(_) => true,
        };
        assert!(harmless, "{written}");
    }
    assert!(matches!(
        refused("a)|(?:b", Kind::Field),
        PatternProblem::NotARegex(_)
    ));
}

/// One fitting pattern in a list is enough,
/// and an empty list fits nothing.
#[test]
fn one_of_a_list_is_enough() {
    let patterns = [read("a", Kind::Field), read("b", Kind::Field)];
    assert!(any_fits(&patterns, "b"));
    assert!(!any_fits(&patterns, "c"));
    assert!(!any_fits(&[], ""));
}

/// A pattern for one path gives that path,
/// with the home folder in place of `~`.
/// One that can fit several gives none.
#[test]
fn a_plain_path_is_known() {
    for (written, expected) in [
        ("/usr/bin/psql", Some("/usr/bin/psql")),
        ("~/bin/my-tool_2", Some("/home/a.b/bin/my-tool_2")),
        ("/usr/bin/python3[.]14", Some("/usr/bin/python3.14")),
        (r"/usr/bin/g\+\+", Some("/usr/bin/g++")),
        ("/usr/bin/a+", None),
        ("/usr/bin/(?:a|b)", None),
        ("/opt/[^/]+/run", None),
        (r"/usr/bin/a\d", None),
    ] {
        assert_eq!(
            read(written, Kind::Program).plain_path().as_deref(),
            expected,
            "{written}"
        );
    }
}

/// A folder is written like a program,
/// and a slash at its end changes nothing.
#[test]
fn a_folder_is_a_path() {
    assert!(read("~/work/", Kind::Folder).fits("/home/a.b/work"));
    assert!(read("~/work", Kind::Folder).fits("/home/a.b/work"));
    assert!(!read("~/work", Kind::Folder).fits("/home/a.b/work/deeper"));
    assert!(read("/", Kind::Folder).fits("/"));
    assert_eq!(refused("work", Kind::Folder), PatternProblem::NoFullPath);
}

/// What:
/// The permissive reader keeps every pattern that is a regex,
/// and says what it noticed about it.
/// Why:
/// A program that warns about a broad pattern still uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('permissive reading', () => {});
/// ```
#[test]
fn a_permissive_pattern_is_read_and_its_flags_reported() {
    let broad: Pattern =
        Pattern::read_permissive(".*", Kind::Field, "/home/a.b").expect("a regex is accepted");
    assert!(broad.fits("anything"));
    assert!(broad.fits("a\nb"));
    assert!(broad.has_a_bare_dot());
    assert!(broad.allows_any_text());
    let filled: Pattern =
        Pattern::read_permissive(".+", Kind::Field, "/home/a.b").expect("a regex is accepted");
    assert!(filled.fits("something"));
    assert!(!filled.fits(""));
    assert!(filled.allows_any_text());
    let narrow: Pattern =
        Pattern::read_permissive("nbg1", Kind::Field, "/home/a.b").expect("a regex is accepted");
    assert!(!narrow.has_a_bare_dot());
    assert!(!narrow.allows_any_text());
    let literal: Pattern = Pattern::read_permissive("LD_PRELOAD", Kind::Field, "/home/a.b")
        .expect("a regex is accepted");
    assert_eq!(literal.literal_text().as_deref(), Some("LD_PRELOAD"));
    let wild: Pattern =
        Pattern::read_permissive("LD_.*", Kind::Field, "/home/a.b").expect("a regex is accepted");
    assert_eq!(wild.literal_text(), None);
    assert!(Pattern::read_permissive("(", Kind::Field, "/home/a.b").is_err());
}

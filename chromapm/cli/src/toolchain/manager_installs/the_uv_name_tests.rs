//! Unit tests of uv's name rule,
//! which every uv comparison in this crate goes through.
//! One control per spelling uv folds together,
//! and the spellings it keeps apart.

use super::the_uv_name::the_uv_name;

#[test]
fn every_run_of_the_three_separators_becomes_one_hyphen_and_the_rest_is_lower_case() {
    // What: the spellings uv folds together, which a real `uv tool install python_dotenv` folded to the tool
    //  `python-dotenv` in this round's probe (uv 0.13.10; `crates/uv-normalize/src/lib.rs`, `normalize`).
    // Why: uv files a tool under this text and prints it in `uv tool list`, so a record and a lock that spell one
    //  tool two ways are one tool exactly when this rule folds them together.
    let cases: [(&str, &str); 8] = [
        ("foo-bar", "foo-bar"),
        ("foo_bar", "foo-bar"),
        ("foo.bar", "foo-bar"),
        ("Foo_Bar", "foo-bar"),
        ("foo--bar", "foo-bar"),
        ("foo-_.bar", "foo-bar"),
        ("python_dotenv", "python-dotenv"),
        ("bar", "bar"),
    ];
    for (spelling, folded) in cases {
        assert_eq!(the_uv_name(spelling), folded, "{spelling}");
    }
}

#[test]
fn the_letters_outside_ascii_and_the_separators_inside_a_name_are_left_alone() {
    // What: the text uv's own `normalize` refuses or keeps as it is: an empty name, and a name whose letters are not
    //  ASCII.
    // Why: uv normalises bytes `A` to `Z` and keeps every other character, so folding a name this crate cannot read
    //  into a shape uv never writes would make two different names look like one tool.
    assert_eq!(the_uv_name(""), "");
    assert_eq!(the_uv_name("naïve-tool"), "naïve-tool");
    assert_eq!(the_uv_name("Ünicode_Name"), "Ünicode-name");
    assert_eq!(the_uv_name("a1-b2.c3"), "a1-b2-c3");
}

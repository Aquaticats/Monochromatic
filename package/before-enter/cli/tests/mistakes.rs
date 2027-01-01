//! What:
//! Rule-file mistakes:
//! unknown names and keys,
//! circles,
//! duplicates,
//! broken files beside good ones.
//! Why:
//! A mistake turns off its rule and the rules naming it,
//! while everything else still works.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// The tests make folders that the program must not look into,
/// and files it cannot use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The path of each rule folder is kept while its files are changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// Shows that the rules without a mistake still work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Its list of mistakes is what most tests here compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Mistakes do not depend on the shell,
/// so bash stands for all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// A function that words a mistake with the rule or string it is in.
/// Why:
/// The words are what a person has to find the mistake by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeWithItsRule } from '@monochromatic-dev/before-enter/preparing_rules/listing_mistakes_once.ts';
/// ```
use before_enter::preparing_rules::listing_mistakes_once::mistake_with_its_rule;

fn messages(files: &[(&str, &str)]) -> (tempfile::TempDir, CompiledProgram) {
    let (home, folder): (tempfile::TempDir, PathBuf) = common::home_with_rules(files);
    let program: CompiledProgram = common::compile_rules(&folder);
    return (home, program);
}

fn joined_mistakes(program: &CompiledProgram) -> String {
    return program
        .mistakes
        .iter()
        .map(|mistake| return mistake.message.clone())
        .collect::<Vec<String>>()
        .join("\n");
}

/// A mistyped key changes what a rule does,
/// so it may not act,
/// and the other rules have nothing to do with it.
#[test]
fn an_unknown_key_turns_one_rule_off() {
    let rules = r#"{"rules":[{"name":"bad","when":"^a","warn":"w","bogus":1},{"name":"good","when":"^b","rewrite":{"replace":"^b","with":"c"}}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("unknown field `bogus`"), "{text}");
    let result = common::evaluate_inline(&[("rules.jsonc", rules)], "b", Shell::Bash, None);
    assert_eq!(result.line, "c");
    drop(home);
}

/// A question about a rule that does not exist has no answer.
#[test]
fn an_unknown_rule_name_turns_the_naming_rule_off() {
    let rules = r#"{"rules":[{"name":"r","when":{"rule":"missing"},"warn":"w"}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("rule \"missing\" is not defined"), "{text}");
    let result = common::evaluate_inline(&[("rules.jsonc", rules)], "a", Shell::Bash, None);
    assert_eq!(result.line, "a");
    drop(home);
}

/// A pattern with a hole in it would match something nobody wrote.
#[test]
fn an_unknown_string_name_turns_the_rule_off() {
    let rules = r#"{"rules":[{"name":"r","when":{"string":"missing"},"warn":"w"}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("string \"missing\" is not defined"), "{text}");
    drop(home);
}

/// Joining them would never end.
#[test]
fn string_names_that_form_a_circle_are_reported_and_off() {
    let rules = r#"{"strings":{"a":{"string":"b"},"b":{"string":"a"}},"rules":[{"name":"uses-a","when":{"string":"a"},"warn":"w"}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("circle"), "{text}");
    let result = common::evaluate_inline(&[("rules.jsonc", rules)], "a", Shell::Bash, None);
    assert_eq!(result.line, "a");
    assert!(result.warnings.is_empty());
    drop(home);
}

/// Asking them would never end.
#[test]
fn rule_names_that_form_a_circle_are_reported_and_off() {
    let rules = r#"{"rules":[{"name":"a","when":{"rule":"b"},"warn":"a"},{"name":"b","when":{"rule":"a"},"warn":"b"},{"name":"c","when":{"rule":"a"},"warn":"c"}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("circle"), "{text}");
    for line in ["a", "b", "c"] {
        let result: EvalResult =
            common::evaluate_inline(&[("rules.jsonc", rules)], line, Shell::Bash, None);
        assert!(result.warnings.is_empty(), "line {line}");
    }
    drop(home);
}

/// Every use of the name has to mean the same thing,
/// whichever file was added last.
#[test]
fn a_duplicate_rule_or_string_name_keeps_the_first_one_read() {
    let rules = r#"{"strings":{"s":"^a"},"rules":[{"name":"dup","when":{"string":"s"},"rewrite":{"replace":"^a","with":"first"}},{"name":"dup","when":"^b","rewrite":{"replace":"^b","with":"second"}}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(
        text.contains("rule name \"dup\" is already taken"),
        "{text}"
    );
    assert_eq!(
        common::evaluate_inline(&[("rules.jsonc", rules)], "a", Shell::Bash, None).line,
        "first"
    );
    assert_eq!(
        common::evaluate_inline(&[("rules.jsonc", rules)], "b", Shell::Bash, None).line,
        "b"
    );
    let duplicate_string = r#"{"strings":{"s":"^a","s":"^b"},"rules":[{"name":"r","when":{"string":"s"},"rewrite":{"replace":"^a","with":"yes"}}]}"#;
    let (home2, program2) = messages(&[("rules.jsonc", duplicate_string)]);
    let text2 = joined_mistakes(&program2);
    assert!(
        text2.contains("string name \"s\" is already taken"),
        "{text2}"
    );
    assert_eq!(
        common::evaluate_inline(&[("rules.jsonc", duplicate_string)], "a", Shell::Bash, None).line,
        "yes"
    );
    drop(home);
    drop(home2);
}

/// One file that is being edited must not switch off all others.
#[test]
fn a_broken_file_is_off_while_a_good_file_still_works() {
    let good = r#"{"rules":[{"name":"npm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    let (home, program) = messages(&[("a-broken.jsonc", "{not json"), ("b-good.jsonc", good)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("not valid .jsonc"), "{text}");
    assert_eq!(
        common::evaluate_inline(
            &[("a-broken.jsonc", "{not json"), ("b-good.jsonc", good)],
            "npm i",
            Shell::Bash,
            None
        )
        .line,
        "pnpm i"
    );
    drop(home);
}

/// It has no place where rules could stand.
#[test]
fn a_file_that_is_not_an_object_is_off_as_a_whole() {
    let (home, program) = messages(&[("rules.jsonc", "[]")]);
    assert!(joined_mistakes(&program).contains("expected an object"));
    drop(home);
}

/// A line can hold several commands,
/// and nobody says which of them the variable is for.
#[test]
fn env_on_a_line_rule_is_a_mistake() {
    let rules = r#"{"rules":[{"name":"line-env","on":"line","when":"a","env":{"X":"1"}}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    assert!(joined_mistakes(&program).contains("\"env\" cannot be used with \"on\": \"line\""));
    drop(home);
}

/// A person wants to fix a rule in one go and not one mistake at a time.
#[test]
fn malformed_rule_fields_are_each_reported() {
    let rules = r#"{"rules":[{"when":"a"},{"name":"no-when"},{"name":"bad-hold","when":"a","hold":"yes"},{"name":"bad-on","when":"a","on":"screen"},{"name":"bad-rewrite","when":"a","rewrite":{"replace":"a","extra":1}}]}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.contains("missing field `name`"), "{text}");
    assert!(
        text.contains("needs \"when\" unless it has a \"rewrite\""),
        "{text}"
    );
    assert!(
        text.contains("hold: invalid type: string \"yes\", expected a boolean"),
        "{text}"
    );
    assert!(
        text.contains("on: unknown variant `screen`, expected `command` or `line`"),
        "{text}"
    );
    assert!(text.contains("rewrite: unknown field `extra`"), "{text}");
    drop(home);
}

/// Editors leave hidden copies behind,
/// and the order of the files decides which rule acts first.
#[test]
fn hidden_files_and_folders_are_passed_over_and_names_are_read_in_byte_order() {
    let home: tempfile::TempDir = common::scratch();
    let folder: PathBuf = home.path().join("rules");
    fs::create_dir_all(folder.join("nested")).expect("make nested");
    fs::write(
        folder.join("b.jsonc"),
        r#"{"rules":[{"name":"dup","when":"^b","rewrite":{"replace":"^b","with":"b-first-in-file"}}]}"#,
    )
    .expect("write b");
    fs::write(
        folder.join("a.jsonc"),
        r#"{"rules":[{"name":"dup","when":"^a","rewrite":{"replace":"^a","with":"a-first"}}]}"#,
    )
    .expect("write a");
    fs::write(
        folder.join(".hidden.jsonc"),
        r#"{"rules":[{"name":"hidden","when":"^h","warn":"h"}]}"#,
    )
    .expect("write hidden");
    fs::write(
        folder.join("nested").join("c.jsonc"),
        r#"{"rules":[{"name":"nested","when":"^n","warn":"n"}]}"#,
    )
    .expect("write nested");
    let program: CompiledProgram = common::compile_rules(&folder);
    let text = joined_mistakes(&program);
    assert!(
        text.contains("rule name \"dup\" is already taken"),
        "{text}"
    );
    let result = before_enter::applying_rules_to_a_line::applying_every_rule::evaluate(
        &program,
        "a",
        Shell::Bash,
        None,
    );
    assert_eq!(result.line, "a-first");
    let hidden = before_enter::applying_rules_to_a_line::applying_every_rule::evaluate(
        &program,
        "h",
        Shell::Bash,
        None,
    );
    assert!(hidden.warnings.is_empty());
    let nested = before_enter::applying_rules_to_a_line::applying_every_rule::evaluate(
        &program,
        "n",
        Shell::Bash,
        None,
    );
    assert!(nested.warnings.is_empty());
    drop(home);
}

/// A name can be searched for,
/// and a number of a line is wrong after the next edit.
#[test]
fn a_mistake_names_the_rule_or_string_and_the_key() {
    let rules = r#"{
  "strings": { "broken": { "concat": ["a", 5] } },
  "rules": [
    { "name": "no-choice", "when": "a", "hold": "yes" },
    { "name": "nested", "when": { "all": ["a", { "not": { "rull": "x" } }] } },
    { "name": "bad-variable", "when": "a", "env": { "A-B": "1" } },
    { "when": "a", "warn": "w" },
    { "parallel": [], "sequence": [] },
    "only text",
  ],
}"#;
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let worded: Vec<String> = program.mistakes.iter().map(mistake_with_its_rule).collect();
    for (start, reason) in [
        ("string \"broken\": concat[1]: ", "a text or an object"),
        ("rule \"no-choice\": hold: ", "expected a boolean"),
        ("rule \"nested\": when.all[1].not: ", "unknown field `rull`"),
        (
            "rule \"bad-variable\": env: ",
            "\"A-B\" is not a variable name",
        ),
        ("a rule without a name: ", "missing field `name`"),
        ("a group: ", "either \"sequence\" or \"parallel\""),
        ("a rule without a name: ", "a rule, which is an object"),
    ] {
        assert!(
            worded
                .iter()
                .any(|text| return text.starts_with(start) && text.contains(reason)),
            "no {start}{reason} in {worded:#?}"
        );
    }
    assert_eq!(worded.len(), 7, "{worded:#?}");
    drop(home);
}

/// The text is shown only after a question and only for a changed line,
/// so a rule without one of them would stay silent and nobody would know why.
#[test]
fn a_text_for_afterwards_needs_a_question_and_a_change() {
    for (rule, reasons) in [
        (
            r#"{"name":"a","rewrite":{"replace":"^a","with":"b"},"afterwards":"t"}"#,
            vec!["\"afterwards\" needs \"hold\": true"],
        ),
        (
            r#"{"name":"a","when":"^a","hold":true,"afterwards":"t"}"#,
            vec!["\"afterwards\" needs a \"rewrite\" or \"env\""],
        ),
        (
            r#"{"name":"a","when":"^a","env":{"B":"1"},"hold":true,"afterwards":"t"}"#,
            vec![],
        ),
        (
            r#"{"name":"a","rewrite":{"replace":"^a","with":"b"},"hold":true,"afterwards":{"string":"nowhere"}}"#,
            vec!["nowhere"],
        ),
    ] {
        let file: String = format!("{{\"rules\":[{rule}]}}");
        let (home, program) = messages(&[("rules.jsonc", file.as_str())]);
        let text = joined_mistakes(&program);
        assert_eq!(program.mistakes.len(), reasons.len(), "{rule}: {text}");
        for reason in reasons {
            assert!(text.contains(reason), "{rule}: {text}");
        }
        drop(home);
    }
}

/// Nothing in such a file has a name yet.
#[test]
fn a_file_with_broken_syntax_is_reported_with_its_line() {
    let rules = "{\n  \"rules\": [\n    { \"name\": \"a\" \"when\": \"a\" },\n  ],\n}";
    let (home, program) = messages(&[("rules.jsonc", rules)]);
    let text = joined_mistakes(&program);
    assert!(text.starts_with("not valid .jsonc on line 3: "), "{text}");
    drop(home);
}

/// A typo at the top of a file must not cost the rules below it.
#[test]
fn a_wrong_section_leaves_the_other_sections_of_its_file_alone() {
    let rule = r#"{"name":"npm","rewrite":{"replace":"^npm","with":"pnpm"}}"#;
    for (section, reason) in [
        (r#""rulez":[]"#, "unknown key \"rulez\""),
        (r#""strings":[]"#, "strings: invalid type: sequence"),
        (r#""strings":{"\ud800":"a"}"#, "strings: "),
    ] {
        let file: String = format!("{{{section},\"rules\":[{rule}]}}");
        let files = [("rules.jsonc", file.as_str())];
        let (home, program) = messages(&files);
        let text = joined_mistakes(&program);
        assert!(text.contains(reason), "{section}: {text}");
        assert_eq!(program.mistakes.len(), 1, "{section}: {text}");
        let result = common::evaluate_inline(&files, "npm i", Shell::Bash, None);
        assert_eq!(result.line, "pnpm i", "{section}");
        drop(home);
    }
    let files = [(
        "rules.jsonc",
        r#"{"strings":{"a":"^a"},"rules":{"name":"not in a list"}}"#,
    )];
    let (home, program) = messages(&files);
    let text = joined_mistakes(&program);
    assert!(text.contains("rules: invalid type: map"), "{text}");
    drop(home);
}

/// Each string here uses the next one twice.
/// Joining it again for every use would take longer than anyone can wait.
#[test]
fn a_string_is_joined_once_however_often_it_is_used() {
    let uses: usize = 64;
    let mut strings: String = String::new();
    for number in 0..uses {
        let next: usize = number + 1;
        strings.push_str(&format!(
            r#""s{number}":{{"concat":[{{"string":"s{next}"}},{{"string":"s{next}"}}]}},"#
        ));
    }
    let file: String = format!(
        r#"{{"strings":{{{strings}"s{uses}":""}},"rules":[{{"name":"r","when":{{"concat":["^npm",{{"string":"s0"}}]}},"rewrite":{{"replace":"^npm","with":"pnpm"}}}}]}}"#
    );
    let result = common::evaluate_inline(
        &[("rules.jsonc", file.as_str())],
        "npm i",
        Shell::Bash,
        None,
    );
    assert_eq!(result.line, "pnpm i");
}

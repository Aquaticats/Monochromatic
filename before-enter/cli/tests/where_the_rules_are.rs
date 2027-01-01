//! What:
//! What `info` prints:
//! the rule folder,
//! how many rules there are,
//! and what is in each file.
//! Why:
//! A person looks here when a rule does nothing,
//! so a file or a mistake that is missing here sends them the wrong way.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Why:
/// One test makes folders where rule files are expected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import the maker of links.
/// What:
/// `symlink` makes a file that points to another one.
/// Why:
/// One test links rule files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The paths that should be printed are put together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// Why:
/// Every test looks at what the program printed and at its exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

const TWO_RULES: &str = r#"{
  "strings": { "end": "(?:\\s|$)" },
  "rules": [
    { "name": "works", "when": "^atop", "warn": "use sudo" },
    { "name": "broken", "when": "^(", "warn": "never seen" },
  ],
}"#;

/// Someone who wants to change a rule needs its file,
/// and the order says which rule acts first.
#[test]
fn every_rule_file_is_listed_with_its_path_and_what_is_in_it() {
    let other = r#"{"rules":[{"warn":"has no name"}]}"#;
    let (home, rules) = common::home_with_rules(&[("b.jsonc", TWO_RULES), ("a.jsonc", other)]);
    let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(output.status.code(), Some(0));
    let text: String = common::stdout_text(&output);
    assert!(
        text.starts_with(&format!("rule folder: {}\n", rules.display())),
        "{text}"
    );
    assert!(
        text.contains("\n3 rules in 2 files, 2 off because of a mistake\n"),
        "{text}"
    );
    let first: String = format!("\n{}\n", rules.join("a.jsonc").display());
    let second: String = format!("\n{}\n", rules.join("b.jsonc").display());
    let (_, from_first) = text.split_once(&first).expect("a.jsonc is listed");
    let (about_first, about_second) = from_first.split_once(&second).expect("b.jsonc is next");
    assert!(
        about_first
            .starts_with("  1 rule: a rule without a name (off because of a mistake)\n  mistake: a rule without a name: "),
        "{text}"
    );
    assert!(
        about_second.starts_with(
            "  2 rules: works, broken (off because of a mistake)\n  1 named string: end\n  mistake: rule \"broken\": "
        ),
        "{text}"
    );
}

/// A file that is not valid has no rules to list,
/// and leaving it out would hide the reason.
#[test]
fn a_file_that_cannot_be_used_is_listed_with_its_mistake() {
    let (home, rules) = common::home_with_rules(&[("broken.jsonc", "{not json")]);
    let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(output.status.code(), Some(0));
    let text: String = common::stdout_text(&output);
    let path: String = rules.join("broken.jsonc").display().to_string();
    assert!(text.contains(&format!("\n{path}\n  0 rules\n")), "{text}");
    assert!(
        text.contains("  mistake: not valid .jsonc on line 1: "),
        "{text}"
    );
}

/// Listing a file that is never read would send a person to edit it in vain.
#[test]
fn a_file_that_is_not_read_is_not_listed() {
    let (home, rules) = common::home_with_rules(&[
        (".hidden.jsonc", TWO_RULES),
        ("notes.json", TWO_RULES),
        ("read.jsonc", TWO_RULES),
    ]);
    fs::create_dir(rules.join("folder.jsonc")).expect("make a folder named like a rule file");
    let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    let text: String = common::stdout_text(&output);
    assert!(text.contains("read.jsonc"), "{text}");
    for name in [".hidden.jsonc", "notes.json\n", "folder.jsonc"] {
        assert!(!text.contains(name), "{name} is in {text}");
    }
}

/// A rule file is often a link into a folder under version control,
/// and a link is read as what it names.
#[test]
fn a_link_is_read_only_when_it_names_a_file() {
    let (home, rules) = common::home_with_rules(&[]);
    let kept: PathBuf = home.path().join("kept");
    fs::create_dir(&kept).expect("make the folder the links name");
    fs::write(kept.join("rules.jsonc"), TWO_RULES).expect("write the linked rule file");
    // What:
    // `symlink` makes a file that points to another one,
    // here to a file,
    // to a folder and to nothing.
    // Why:
    // Only the first of them holds rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(join(kept, 'rules.jsonc'), join(rules, 'linked.jsonc'));
    // ```
    symlink(kept.join("rules.jsonc"), rules.join("linked.jsonc")).expect("link a rule file");
    symlink(&kept, rules.join("folder-link.jsonc")).expect("link a folder");
    symlink(home.path().join("nowhere"), rules.join("dangling.jsonc")).expect("link nothing");
    let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    let text: String = common::stdout_text(&output);
    assert!(text.contains("linked.jsonc"), "{text}");
    for name in ["folder-link.jsonc", "dangling.jsonc"] {
        assert!(!text.contains(name), "{name} is in {text}");
    }
}

/// Someone who has just installed the program has no folder yet,
/// and needs its path more than anyone else.
#[test]
fn a_missing_or_empty_folder_is_still_named() {
    let home: tempfile::TempDir = common::scratch();
    let folder: PathBuf = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("before-enter");
    let named: String = format!("rule folder: {}\n", folder.display());
    let missing: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(missing.status.code(), Some(0));
    let missing_text: String = common::stdout_text(&missing);
    assert!(missing_text.starts_with(&named), "{missing_text}");
    assert!(
        missing_text.contains("no rule files: make this folder"),
        "{missing_text}"
    );
    fs::create_dir_all(&folder).expect("make rule folder");
    let empty: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(empty.status.code(), Some(0));
    let empty_text: String = common::stdout_text(&empty);
    assert!(empty_text.starts_with(&named), "{empty_text}");
    assert!(
        empty_text.contains("no rule files: files in this folder"),
        "{empty_text}"
    );
}

/// An empty variable counts as not set,
/// and then the folder is the usual one in the home folder.
#[test]
fn the_folder_is_in_the_home_folder_when_no_other_is_set() {
    let home: tempfile::TempDir = common::scratch();
    let output: Output =
        common::run_cli_in_home(&["info"], "", home.path(), &[("XDG_CONFIG_HOME", "")]);
    let folder: PathBuf = home
        .path()
        .join(".config")
        .join("monochromatic-dev")
        .join("before-enter");
    let text: String = common::stdout_text(&output);
    assert!(
        text.starts_with(&format!("rule folder: {}\n", folder.display())),
        "{text}"
    );
}

/// Being switched off is one of the reasons why no rule acts,
/// so this must be said and must not stop the answer.
#[test]
fn being_switched_off_is_said_and_the_rules_are_still_listed() {
    let one_rule = r#"{"rules":[{"name":"works","when":"^atop","warn":"use sudo"}]}"#;
    for (value, is_off) in [("off", true), ("on", false)] {
        let output: Output = common::run_cli(
            &["info"],
            "",
            &[("r.jsonc", one_rule)],
            &[("BEFORE_ENTER", value)],
        );
        assert_eq!(output.status.code(), Some(0));
        let text: String = common::stdout_text(&output);
        assert_eq!(text.contains("switched off"), is_off, "{text}");
        assert!(text.contains("\n1 rule in 1 file\n"), "{text}");
        assert!(text.contains("  1 rule: works\n"), "{text}");
    }
}

/// The help is where someone looks first.
#[test]
fn the_help_says_where_rules_are_and_names_the_command() {
    let output: Output = common::run_cli(&["--help"], "", &[], &[]);
    let text: String = common::stdout_text(&output);
    assert!(
        text.contains("${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/before-enter/"),
        "{text}"
    );
    assert!(text.contains("before-enter info"), "{text}");
}

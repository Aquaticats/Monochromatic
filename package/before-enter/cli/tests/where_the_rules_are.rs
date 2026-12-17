//! What:
//! What `info` prints:
//! the rule folder,
//! what is in each file,
//! and facts about the program.
//! Why:
//! A person looks here when a rule does nothing,
//! so a file or a mistake that is missing here sends them the wrong way.

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Why:
/// The tests write rule files and set the time of their last change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, utimesSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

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

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in.
/// Why:
/// The time of a change is given as its distance from the start of 1970.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// ```
use std::time::Duration;

/// Import the start of 1970.
/// What:
/// `UNIX_EPOCH` is the moment from which computers count time.
/// Why:
/// A day after it has a date that anyone can check by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const epoch = new Date(0);
/// ```
use std::time::UNIX_EPOCH;

const TWO_RULES: &str = r#"{
  "strings": { "end": "(?:\\s|$)" },
  "rules": [
    { "name": "works", "when": "^atop", "warn": "use sudo" },
    { "name": "broken", "when": "^(", "warn": "never seen" },
  ],
}"#;

/// Someone who wants to change a rule needs its file and its line,
/// and the order says which rule acts first.
#[test]
fn every_rule_file_is_listed_with_its_path_and_what_is_in_it() {
    let other = r#"{"rules":[{"warn":"has no name"}]}"#;
    let (home, rules) = common::home_with_rules(&[("b.jsonc", TWO_RULES), ("a.jsonc", other)]);
    let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(output.status.code(), Some(0));
    let text: String = common::stdout_text(&output);
    assert!(
        text.contains(&format!("\nrule folder: {}\n", rules.display())),
        "{text}"
    );
    let first: String = format!("\n{}\n", rules.join("a.jsonc").display());
    let second: String = format!("\n{}\n", rules.join("b.jsonc").display());
    let (_, from_first) = text.split_once(&first).expect("a.jsonc is listed");
    let (about_first, about_second) = from_first.split_once(&second).expect("b.jsonc is next");
    assert!(
        about_first.contains(&format!("  size: {} bytes\n", other.len())),
        "{text}"
    );
    assert!(
        about_first.contains("  rule without a name on line 1, off because of a mistake\n"),
        "{text}"
    );
    assert!(about_first.contains("  mistake: "), "{text}");
    assert!(
        about_second.contains(&format!("  size: {} bytes\n", TWO_RULES.len())),
        "{text}"
    );
    let line_of = |words: &str| -> usize {
        return TWO_RULES
            .lines()
            .position(|line| return line.contains(words))
            .expect("the words are in the file")
            + 1;
    };
    let end: usize = line_of("\"end\"");
    let works: usize = line_of("\"works\"");
    let broken: usize = line_of("\"broken\"");
    assert!(
        about_second.contains(&format!("  string end on line {end}\n")),
        "{text}"
    );
    assert!(
        about_second.contains(&format!("  rule works on line {works}\n")),
        "{text}"
    );
    assert!(
        about_second.contains(&format!(
            "  rule broken on line {broken}, off because of a mistake\n"
        )),
        "{text}"
    );
    assert!(
        about_second.contains(&format!(
            "  mistake: {}:{broken}:",
            rules.join("b.jsonc").display()
        )),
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
    assert!(text.contains(&format!("\n{path}\n")), "{text}");
    assert!(text.contains(&format!("  mistake: {path}:")), "{text}");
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

/// The time tells whether an edit was saved,
/// so it has to be the one a clock on the wall would show.
#[test]
fn the_time_of_the_last_change_is_in_the_time_zone_of_the_person() {
    let (home, rules) = common::home_with_rules(&[("r.jsonc", TWO_RULES)]);
    let one_day: Duration = Duration::from_secs(24 * 60 * 60);
    fs::File::options()
        .write(true)
        .open(rules.join("r.jsonc"))
        .expect("open rule file")
        .set_modified(UNIX_EPOCH + one_day)
        .expect("set the time of the last change");
    for (zone, expected) in [
        ("UTC", "  changed: 1970-01-02 00:00:00 +00:00\n"),
        ("Asia/Tokyo", "  changed: 1970-01-02 09:00:00 +09:00\n"),
    ] {
        let output: Output = common::run_cli_in_home(&["info"], "", home.path(), &[("TZ", zone)]);
        let text: String = common::stdout_text(&output);
        assert!(text.contains(expected), "{zone}: {text}");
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
    let named: String = format!("\nrule folder: {}\n", folder.display());
    let missing: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(missing.status.code(), Some(0));
    let missing_text: String = common::stdout_text(&missing);
    assert!(missing_text.contains(&named), "{missing_text}");
    assert!(
        missing_text.contains("no rule files: make this folder"),
        "{missing_text}"
    );
    fs::create_dir_all(&folder).expect("make rule folder");
    let empty: Output = common::run_cli_in_home(&["info"], "", home.path(), &[]);
    assert_eq!(empty.status.code(), Some(0));
    let empty_text: String = common::stdout_text(&empty);
    assert!(empty_text.contains(&named), "{empty_text}");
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
        text.contains(&format!("\nrule folder: {}\n", folder.display())),
        "{text}"
    );
}

/// Being switched off is one of the reasons why no rule acts,
/// so this must not stop the answer.
#[test]
fn it_names_the_program_and_says_whether_it_is_switched_off() {
    for (value, expected) in [
        ("off", "\nswitched off: yes, by BEFORE_ENTER=off\n"),
        ("on", "\nswitched off: no\n"),
    ] {
        let output: Output = common::run_cli(
            &["info"],
            "",
            &[("r.jsonc", TWO_RULES)],
            &[("BEFORE_ENTER", value)],
        );
        assert_eq!(output.status.code(), Some(0));
        let text: String = common::stdout_text(&output);
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("  rule works on line "), "{text}");
        assert!(
            text.starts_with(&format!("before-enter {}\n", env!("CARGO_PKG_VERSION"))),
            "{text}"
        );
        assert!(
            text.contains(&format!("\nlicense: {}\n", env!("CARGO_PKG_LICENSE"))),
            "{text}"
        );
        let program: PathBuf = fs::canonicalize(env!("CARGO_BIN_EXE_before-enter"))
            .expect("find the program under test");
        assert!(
            text.contains(&format!("\nprogram: {}\n", program.display())),
            "{text}"
        );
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

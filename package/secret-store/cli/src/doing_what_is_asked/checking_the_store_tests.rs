//! What:
//! Whether labels can be trusted on this computer.
//! Why:
//! With AppArmor that depends on a setting which most people never heard of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('trusting labels', () => {});
//! ```

/// What:
/// Files.
/// Why:
/// The setting is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// The setting of this computer stays as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// The first two have to say yes for a warning,
/// and the last one compares a shell with the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anyoneMayTakeALabel, namesALabel } from './checking_the_store.ts';
/// ```
use super::{
    MARK,
    anyone_may_take_a_label,
    names_a_label,
    replaced_in_this_shell,
};

/// What:
/// The checked rules.
/// Why:
/// Some name a label and others do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// Only a 0 means that any program may take a label.
/// Without the file there is no AppArmor.
#[test]
fn the_setting_is_understood() {
    let setting = fixture("who-may-take-a-label").join("setting");
    assert!(!anyone_may_take_a_label(&setting));
    for (text, expected) in [("0\n", true), ("1\n", false), ("", false)] {
        fs::write(&setting, text).expect("writes");
        assert_eq!(anyone_may_take_a_label(&setting), expected, "{text:?}");
    }
}

/// A rule without a label does not depend on the setting.
#[test]
fn only_rules_with_a_label_count() {
    for (labels, expected) in [(r#", "labels": ["app"]"#, true), ("", false)] {
        let source: String = format!(
            r#"{{ "appPasswords": {{
                "one": {{ "apps": ["/bin/a"], "read": ["A"] }},
                "two": {{ "apps": ["/bin/b"], "read": ["B"]{labels} }}
            }} }}"#
        );
        let rules: Rules = Rules::read(&source, "/home/you").expect("has no mistake");
        assert_eq!(names_a_label(&rules), expected, "{source}");
    }
}

/// Something else in the place of a stand-in is found,
/// and a missing one as well.
/// Outside of its folders a secret is not expected,
/// and in an ordinary shell none is.
#[test]
fn only_what_should_be_here_is_missed() {
    let source: &str = r#"{ "secrets": {
      "HERE": { "goesTo": ["a[.]example"], "sentIn": ["authorization"] },
      "WORK": { "goesTo": ["a[.]example"], "sentIn": ["authorization"], "inFolders": ["~/work"] },
      "ONLY_REAL": { "realValueWithoutLimitsFor": ["/usr/bin/a"] }
    } }"#;
    let rules: Rules = Rules::read(source, "/home/you").expect("has no mistake");
    for (folder, mark, here, expected) in [
        ("/home/you", true, "standin-HERE-1-1-a", vec![]),
        ("/home/you", true, "a real value", vec!["HERE"]),
        ("/home/you/work/a", true, "standin-HERE-1-1-a", vec!["WORK"]),
        ("/home/you/work/a", false, "a real value", vec![]),
    ] {
        let findings = replaced_in_this_shell(&rules, folder, |name| {
            return match name {
                MARK if mark => Some(String::from("1")),
                "HERE" => Some(String::from(here)),
                _ => None,
            };
        });
        let mut names: Vec<&str> = Vec::new();
        for finding in &findings {
            names.push(finding.split(' ').next().unwrap_or_default());
        }
        assert_eq!(names, expected, "{folder} {here}");
    }
}

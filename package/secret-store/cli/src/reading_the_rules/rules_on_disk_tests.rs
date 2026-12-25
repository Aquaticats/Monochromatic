//! What:
//! Noticing changes of the rules file.
//! Why:
//! A rule that was taken away must stop counting at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('rules on disk', () => {});
//! ```

/// What:
/// The standard library's files.
/// Why:
/// The tests change the file from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rename, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// A value that several owners share.
/// Why:
/// Two answers can be compared by whether they are the very same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `a === b` for objects.
/// ```
use std::sync::Arc;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The type under test.
/// Why:
/// Every test asks one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RulesOnDisk } from './rules_on_disk.ts';
/// ```
use super::RulesOnDisk;

/// Without a change the same rules come back without reading again,
/// and a new file counts at once.
#[test]
fn a_change_counts_at_once() {
    let folder = fixture("rules-on-disk");
    let path = folder.join("rules.jsonc");
    fs::write(&path, r#"{ "secrets": { "A": {} } }"#).expect("writes");
    let rules = RulesOnDisk::new(path.clone(), String::from("/home/you"));
    let first = rules.current().expect("has no mistakes");
    assert!(Arc::ptr_eq(
        &first,
        &rules.current().expect("has no mistakes")
    ));
    let next = folder.join("next");
    fs::write(&next, r#"{ "secrets": { "B": {} } }"#).expect("writes");
    fs::rename(&next, &path).expect("takes its place");
    let second = rules.current().expect("has no mistakes");
    assert_eq!(second.secrets[0].name.as_text(), "B");
    assert_eq!(first.secrets[0].name.as_text(), "A");
}

/// With a mistake there are no rules at all,
/// not even the ones from before,
/// and a repaired file counts again.
#[test]
fn a_mistake_takes_the_old_rules_away() {
    let folder = fixture("rules-with-a-mistake");
    let path = folder.join("rules.jsonc");
    let rules = RulesOnDisk::new(path.clone(), String::from("/home/you"));
    for (number, (source, is_good)) in [("{}", true), ("{", false), ("{ }", true)]
        .into_iter()
        .enumerate()
    {
        let next = folder.join(number.to_string());
        fs::write(&next, source).expect("writes");
        fs::rename(&next, &path).expect("takes its place");
        assert_eq!(rules.current().is_ok(), is_good, "{source}");
    }
}

/// A missing file is a mistake that names it.
#[test]
fn a_missing_file_is_told() {
    let path = fixture("no-rules").join("rules.jsonc");
    let mistakes = RulesOnDisk::new(path.clone(), String::new())
        .current()
        .expect_err("is not there");
    assert!(
        mistakes[0].problem.contains(&path.display().to_string()),
        "{mistakes:?}"
    );
}

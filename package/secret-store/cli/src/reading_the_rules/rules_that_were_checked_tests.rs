//! What:
//! Reading whole rules files.
//! Why:
//! One mistake has to stop everything,
//! and the person has to find it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('rules that were checked', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test reads a rules file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from './rules_that_were_checked.ts';
/// ```
use super::Rules;

/// What:
/// The mistakes in a rules file,
/// one text for each.
/// Why:
/// A file without one gives an empty list,
/// which every test that expects a mistake would notice.
fn mistakes(source: &str) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Err(found) = Rules::read(source, "/home/you") {
        for mistake in found {
            texts.push(mistake.to_string());
        }
    }
    return texts;
}

/// What:
/// Checks that a file has one mistake,
/// at this place and with these words in it.
/// Why:
/// Most tests look for exactly that.
fn has_one_mistake(
    source: &str,
    place: &str,
    words: &str,
) {
    let found: Vec<String> = mistakes(source);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with(&format!("{place}: ")), "{found:?}");
    assert!(found[0].contains(words), "{found:?}");
}

/// A file with every key in it is read,
/// with comments and commas at the end.
#[test]
fn a_file_with_everything_is_read() {
    let source: &str = r#"{
      // The key for GitHub.
      "secrets": {
        "GH_TOKEN": {
          "goesTo": ["api[.]github[.]com"],
          "sentIn": ["authorization"],
          "sentInAddress": ["access_token"],
          "sentInPath": ["/bot"],
      "sentInText": ["token"],
          "alsoCalled": ["GITHUB_TOKEN"],
          "realValueFor": ["~/bin/tool"],
          "realValueWithoutLimitsFor": ["/usr/bin/other"],
        },
      },
      "appPasswords": { "database": { "apps": ["/usr/bin/psql"], "read": ["PG_[A-Z]+"] } },
    }"#;
    let rules = Rules::read(source, "/home/you").expect("has no mistakes");
    let secret = &rules.secrets[0];
    assert_eq!(secret.name.as_text(), "GH_TOKEN");
    assert!(secret.goes_to[0].fits("api.github.com"));
    assert!(secret.sent_in[0].fits("Authorization"));
    assert!(secret.sent_in_address[0].fits("access_token"));
    assert!(secret.sent_in_path[0].fits("/bot"));
    assert!(secret.sent_in_text[0].fits("token"));
    assert_eq!(secret.also_called[0].as_text(), "GITHUB_TOKEN");
    assert!(secret.real_value_for[0].fits("/home/you/bin/tool"));
    assert!(secret.real_value_without_limits_for[0].fits("/usr/bin/other"));
    let app_password = &rules.app_passwords[0];
    assert_eq!(app_password.name.as_text(), "database");
    assert!(app_password.apps[0].fits("/usr/bin/psql"));
    assert!(app_password.read[0].fits("PG_PASSWORD"));
}

/// An empty file object gives rules that allow nothing.
#[test]
fn no_rules_allow_nothing() {
    let rules = Rules::read("{}", "/home/you").expect("has no mistakes");
    assert!(rules.secrets.is_empty());
    assert!(rules.app_passwords.is_empty());
}

/// Only a secret that goes to a site and is found in a request gets a stand-in.
/// One that a program needs as it is never does.
#[test]
fn a_stand_in_needs_a_site_and_a_place() {
    let source: &str = r#"{ "secrets": {
      "SENT": { "goesTo": ["a[.]example"], "sentIn": ["authorization"] },
      "ONLY_REAL": { "goesTo": ["a[.]example"], "realValueFor": ["/usr/bin/tool"] },
      "LOCKS_A_BACKUP": { "realValueWithoutLimitsFor": ["/usr/bin/restic"] }
    } }"#;
    let rules = Rules::read(source, "/home/you").expect("has no mistakes");
    let answers: Vec<bool> = rules
        .secrets
        .iter()
        .map(|secret| return secret.gets_a_stand_in())
        .collect();
    assert_eq!(answers, [true, false, false]);
}

/// A mistyped key is a mistake and is named.
#[test]
fn an_unknown_key_is_a_mistake() {
    for source in [
        r#"{ "secret": {} }"#,
        r#"{ "secrets": { "A": { "goesto": [] } } }"#,
        r#"{ "appPasswords": { "a": { "apps": ["/a"], "read": ["A"], "give": "x" } } }"#,
    ] {
        let found = mistakes(source);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("unknown field"), "{found:?}");
    }
}

/// Broken JSONC is told with its line.
#[test]
fn broken_syntax_is_told_with_its_line() {
    has_one_mistake("{\n  \"secrets\": {,\n}", "rules.jsonc", "line 2");
}

/// Parts that need each other are asked for.
#[test]
fn parts_that_need_each_other_are_asked_for() {
    has_one_mistake(
        r#"{ "secrets": { "A": { "sshKey": true, "goesTo": ["a[.]example"], "sentIn": ["x"] } } }"#,
        "secrets.A",
        "never sent anywhere",
    );
    has_one_mistake(
        r#"{ "secrets": { "A": { "sentIn": ["authorization"] } } }"#,
        "secrets.A",
        "goesTo has to say",
    );
    has_one_mistake(
        r#"{ "secrets": { "A": { "goesTo": ["a[.]example"] } } }"#,
        "secrets.A",
        "where in a request",
    );
    has_one_mistake(
        r#"{ "secrets": { "A": { "realValueFor": ["/usr/bin/a"] } } }"#,
        "secrets.A",
        "realValueWithoutLimitsFor",
    );
    has_one_mistake(
        r#"{ "appPasswords": { "a": { "apps": [], "read": ["A"] } } }"#,
        "appPasswords.a.apps",
        "at least one program",
    );
    has_one_mistake(
        r#"{ "appPasswords": { "a": { "apps": ["/a"], "read": [] } } }"#,
        "appPasswords.a.read",
        "at least one secret",
    );
}

/// A refused pattern is told with its place in the list.
#[test]
fn a_refused_pattern_is_found_again() {
    has_one_mistake(
        r#"{ "secrets": { "A": { "goesTo": ["a[.]example", "api.github.com"], "sentIn": ["authorization"] } } }"#,
        "secrets.A.goesTo[1]",
        "[.]",
    );
}

/// Two secrets cannot have the same variable,
/// not by their other names and not by being there twice.
#[test]
fn a_variable_belongs_to_one_secret() {
    let twice: &str = r#"{ "secrets": { "A": {}, "A": {} } }"#;
    let borrowed: &str = r#"{ "secrets": { "A": {}, "B": { "alsoCalled": ["A"] } } }"#;
    has_one_mistake(twice, "secrets.A", "already taken by A");
    has_one_mistake(borrowed, "secrets.B", "already taken by A");
    has_one_mistake(
        r#"{ "appPasswords": { "a": { "apps": ["/a"], "read": ["A"] }, "a": { "apps": ["/b"], "read": ["B"] } } }"#,
        "appPasswords.a",
        "another entry",
    );
}

/// Every mistake is told at once,
/// also those of an entry whose name cannot be used,
/// and no rules come out.
#[test]
fn all_mistakes_are_told_at_once() {
    let found = mistakes(
        r#"{ "secrets": { "a/b": { "goesTo": ["("], "sentIn": ["."] }, "B": { "alsoCalled": ["9"] } } }"#,
    );
    let mut places: Vec<&str> = Vec::new();
    for mistake in &found {
        places.push(mistake.split(": ").next().unwrap_or_default());
    }
    assert_eq!(
        places,
        [
            "secrets.a/b.goesTo[0]",
            "secrets.a/b.sentIn[0]",
            "secrets.a/b",
            "secrets.B.alsoCalled[0]"
        ]
    );
}

/// A site gets the secrets whose rules name it,
/// and a secret without a stand-in is never among them.
#[test]
fn a_site_gets_only_its_own_secrets() {
    let source: &str = r#"{ "secrets": {
      "A": { "goesTo": ["a[.]example"], "sentIn": ["authorization"] },
      "BOTH": { "goesTo": ["a[.]example", "b[.]example"], "sentIn": ["authorization"] },
      "REAL": { "goesTo": ["a[.]example"], "realValueFor": ["/usr/bin/tool"] }
    } }"#;
    let rules = Rules::read(source, "/home/you").expect("has no mistakes");
    for (site, expected) in [
        ("a.example", vec!["A", "BOTH"]),
        ("b.example", vec!["BOTH"]),
        ("c.example", vec![]),
    ] {
        let mut names: Vec<&str> = Vec::new();
        for rule in rules.for_site(site) {
            names.push(rule.name.as_text());
        }
        assert_eq!(names, expected, "{site}");
    }
}

/// The names of the secrets that count in a folder,
/// in the order in which they do.
fn names_in(
    rules: &Rules,
    folder: &str,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for secret in rules.in_folder(folder) {
        names.push(secret.name.as_text().to_owned());
    }
    return names;
}

/// A folder counts with everything in it and with nothing beside it.
/// The rule for the folder furthest in comes first,
/// and one without folders last.
#[test]
fn a_rule_can_be_for_folders() {
    let source: &str = r#"{ "secrets": {
      "EVERYWHERE": {},
      "WORK": { "inFolders": ["~/work"], "alsoCalled": ["KEY"] },
      "CUSTOMER": { "inFolders": ["~/work/customer-[a-z]+", "/srv/customer"], "alsoCalled": ["KEY"] }
    } }"#;
    let rules = Rules::read(source, "/home/you").expect("has no mistakes");
    assert!(rules.depend_on_the_folder());
    for (folder, expected) in [
        ("/home/you", vec!["EVERYWHERE"]),
        ("/home/you/work", vec!["WORK", "EVERYWHERE"]),
        ("/home/you/work/other/deep", vec!["WORK", "EVERYWHERE"]),
        ("/home/you/work-too", vec!["EVERYWHERE"]),
        (
            "/home/you/work/customer-a/src",
            vec!["CUSTOMER", "WORK", "EVERYWHERE"],
        ),
        ("/srv/customer", vec!["CUSTOMER", "EVERYWHERE"]),
        ("", vec!["EVERYWHERE"]),
    ] {
        assert_eq!(names_in(&rules, folder), expected, "{folder}");
    }
    let without = Rules::read(r#"{ "secrets": { "A": {} } }"#, "/home/you").expect("reads");
    assert!(!without.depend_on_the_folder());
}

/// Two secrets share a variable only when the folder decides between them.
#[test]
fn a_shared_variable_needs_folders() {
    has_one_mistake(
        r#"{ "secrets": { "A": { "alsoCalled": ["KEY"] }, "B": { "alsoCalled": ["KEY"], "inFolders": ["~/b"] } } }"#,
        "secrets.B",
        "only if both have inFolders",
    );
    has_one_mistake(
        r#"{ "secrets": { "A": { "inFolders": ["~/a"] }, "A": { "inFolders": ["~/b"] } } }"#,
        "secrets.A",
        "already taken by A",
    );
    has_one_mistake(
        r#"{ "secrets": { "A": { "inFolders": ["work"] } } }"#,
        "secrets.A.inFolders[0]",
        "full path",
    );
}

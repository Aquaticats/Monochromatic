//! What:
//! Filling in the settings for other programs.
//! Why:
//! A place that stays empty would only show at the installation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('texts for other programs', () => {});
//! ```

/// What:
/// The type for a borrowed path.
/// Why:
/// Home folders can have strange names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The functions under test.
/// Why:
/// Every test makes a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceFor /* ... */ } from './texts_for_other_programs.ts';
/// ```
use super::{
    CONTAINERS,
    FIRST_RULES,
    door_for,
    for_apparmor,
    for_containers_hooks,
    for_sudo,
    for_systemd,
    service_for,
};

/// What:
/// The names under which the service gets its keys.
/// Why:
/// The settings have to use the same ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HANDED_OVER } from '../being_the_service/from_start_to_end.ts';
/// ```
use crate::{
    being_the_service::from_start_to_end::HANDED_OVER,
    places_on_this_computer::{
        a_person::Person,
        where_everything_is::HOOKS_FOR_CONTAINERS,
    },
    reading_the_rules::rules_that_were_checked::Rules,
};

/// What:
/// A person with a home folder of this name.
/// Why:
/// The rest is the same in every test.
fn person(home: &str) -> Person {
    return Person {
        name: String::from("you"),
        number: 1000,
        group: 1001,
        home: home.into(),
        shell: "/bin/sh".into(),
    };
}

/// No place is left empty in any of the texts.
#[test]
fn every_place_is_filled() {
    let you = person("/home/you");
    for text in [
        service_for(&you, 777),
        door_for(&you, 4000),
        for_sudo(),
        for_apparmor(),
        for_containers_hooks("/usr/local/bin/secret"),
    ] {
        let mut rest: &str = &text;
        while let Some((_, behind)) = rest.split_once('{') {
            assert!(
                !behind.starts_with(|sign: char| return sign.is_ascii_uppercase()),
                "{behind}"
            );
            rest = behind;
        }
    }
}

/// The service gets every file under the name that it looks for.
#[test]
fn the_names_of_the_keys_agree() {
    let text = service_for(&person("/home/you"), 777);
    for name in [
        HANDED_OVER.authority_key,
        HANDED_OVER.authority_certificate,
        HANDED_OVER.number_of_the_folder,
    ] {
        assert!(
            text.contains(&format!("\nLoadCredential={name}:/")),
            "{name}"
        );
    }
}

/// Signs that mean something to systemd are written so that they do not.
#[test]
fn strange_paths_are_written_safely() {
    assert_eq!(
        for_systemd(Path::new("/home/a b\"c\\d%h")),
        r#""/home/a b\"c\\d%%h""#
    );
    assert!(
        service_for(&person("/home/50%off"), 777)
            .contains("BindReadOnlyPaths=-/home/50%%off/.config/secret:")
    );
}

/// Podman is told to look in the folder of our hook,
/// and it keeps the folders of hooks that the person set.
#[test]
fn podman_keeps_the_hooks_of_the_person() {
    assert!(CONTAINERS.contains(HOOKS_FOR_CONTAINERS), "{CONTAINERS}");
    assert!(
        CONTAINERS.contains(&format!(
            "hooks_dir = [\"{HOOKS_FOR_CONTAINERS}\", {{append = true}}]"
        )),
        "{CONTAINERS}"
    );
}

/// The first rules can be read and allow nothing.
/// The examples in them are right as well,
/// once they are no comments any more.
#[test]
fn the_first_rules_and_their_examples_are_right() {
    let first = Rules::read(FIRST_RULES, "/home/you").expect("has no mistakes");
    assert!(first.secrets.is_empty() && first.app_passwords.is_empty());
    let mut examples: String = String::new();
    for line in FIRST_RULES.lines() {
        let is_example: bool = match line.trim_start().strip_prefix("// ") {
            Some(text) => text.starts_with(['"', '}']) || text.starts_with("  "),
            None => false,
        };
        examples.push_str(&if is_example {
            line.replacen("// ", "", 1)
        } else {
            line.to_owned()
        });
        examples.push('\n');
    }
    let read = Rules::read(&examples, "/home/you").expect("the examples have no mistakes");
    assert_eq!(read.secrets.len(), 3);
    assert!(read.secrets[0].gets_a_stand_in());
}

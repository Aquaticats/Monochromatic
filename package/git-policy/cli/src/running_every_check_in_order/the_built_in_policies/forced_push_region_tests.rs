//! What:
//!  Controls for how the forced-push policy reads push arguments and configuration.
//! Why:
//!  Every force spelling Git accepts must reach the probe,
//!  every push without one must return before starting Git,
//!  and only the exact protected ref is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(pushIntent(['-f', 'origin', 'main'])).toBe('force');
//! expect(configuredPushMayForce(snapshot)).toBe(true);
//! ```

use super::{
    PROTECTED_REF,
    PushIntent,
    configured_push_intent,
    deletes_the_protected_branch,
    push_intent,
    push_repository,
    targets_the_protected_branch,
};
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
use std::ffi::OsString;

/// Arguments as the check receives them.
fn words(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// A configuration snapshot whose entries came from the local scope.
fn snapshot(entries: &[(&str, &str)]) -> ConfigSnapshot {
    let mut bytes: Vec<u8> = Vec::new();
    for (key, value) in entries {
        bytes.extend_from_slice(b"local\0");
        bytes.extend_from_slice(key.as_bytes());
        bytes.push(b'\n');
        bytes.extend_from_slice(value.as_bytes());
        bytes.push(0);
    }
    return ConfigSnapshot::parse(bytes.as_slice(), true).expect("a valid listing");
}

/// A push without force or deletion asks for no Git start.
#[test]
fn plain_and_dry_run_pushes_are_not_force() {
    for values in [
        vec!["origin", "main"],
        vec!["origin", "main:refs/heads/main"],
        vec!["-n", "-f", "origin", "main"],
        vec!["-f", "--no-force", "origin", "main"],
        vec!["--force-if-includes", "origin", "main"],
        vec!["--tags"],
        vec!["--all"],
        vec!["origin", ":"],
        vec!["--unknown"],
        vec!["--no-force", "origin", "main"],
    ] {
        assert_eq!(
            push_intent(words(values.as_slice()).as_slice()),
            PushIntent::NotForce,
            "{values:?}"
        );
    }
}

/// Every accepted force spelling reaches the probe as forcing.
#[test]
fn force_spellings_reach_the_probe() {
    for values in [
        vec!["-f", "origin", "main"],
        vec!["-fu", "origin", "main"],
        vec!["--force", "origin", "main"],
        vec!["--force-with-lease", "origin", "main"],
        vec!["--force-with-lease=main:abc", "origin", "main"],
        vec![
            "--force-with-lease",
            "--force-if-includes",
            "origin",
            "main",
        ],
        vec!["--mirror", "origin"],
        vec!["-f", "--all"],
        vec!["-f", "origin", "other"],
        vec!["origin", "+main"],
        vec!["origin", "+HEAD:main"],
        vec!["origin", "+main:refs/heads/main"],
        vec!["origin", "+refs/heads/*:refs/heads/*"],
        vec!["origin", "+:main"],
        vec!["-f", "--tags"],
    ] {
        assert_eq!(
            push_intent(words(values.as_slice()).as_slice()),
            PushIntent::Force,
            "{values:?}"
        );
    }
}

/// Deletion-only spellings reach the probe as deleting.
#[test]
fn deletion_spellings_reach_the_probe() {
    for values in [
        vec!["--prune", "origin"],
        vec!["--delete", "origin", "main"],
        vec!["origin", ":main"],
    ] {
        assert_eq!(
            push_intent(words(values.as_slice()).as_slice()),
            PushIntent::Delete,
            "{values:?}"
        );
    }
}

/// A bare push without a force spelling checks only the configuration.
#[test]
fn a_bare_push_waits_for_the_configuration() {
    for values in [vec![], vec!["origin"], vec!["--quiet", "origin"]] {
        assert_eq!(
            push_intent(words(values.as_slice()).as_slice()),
            PushIntent::BareNeedsConfigurationCheck,
            "{values:?}"
        );
    }
}

/// Configured forced or deleting refspecs and a true mirror are the only configuration that can force.
#[test]
fn configured_push_refspecs_and_mirror_may_force() {
    for (entries, expected) in [
        (
            vec![("remote.origin.push", "+refs/heads/main:refs/heads/main")],
            PushIntent::Force,
        ),
        (vec![("remote.origin.push", "+main")], PushIntent::Force),
        (vec![("remote.origin.push", ":main")], PushIntent::Delete),
        (
            vec![("remote.origin.push", "+:refs/heads/*")],
            PushIntent::Force,
        ),
        (
            vec![("remote.origin.push", "refs/heads/main:refs/heads/main")],
            PushIntent::NotForce,
        ),
        (vec![("remote.origin.push", ":")], PushIntent::NotForce),
        (vec![("remote.origin.mirror", "true")], PushIntent::Force),
        (
            vec![("remote.origin.mirror", "false")],
            PushIntent::NotForce,
        ),
        (
            vec![("branch.main.merge", "refs/heads/main")],
            PushIntent::NotForce,
        ),
        (vec![("push.default", "matching")], PushIntent::NotForce),
        (
            vec![("remote.origin.upstream.url", "+main")],
            PushIntent::NotForce,
        ),
        (
            vec![("remote.upstream.push", "+refs/heads/main:refs/heads/main")],
            PushIntent::NotForce,
        ),
        (
            vec![("remote.upstream.mirror", "true")],
            PushIntent::NotForce,
        ),
    ] {
        assert_eq!(
            configured_push_intent(&snapshot(entries.as_slice()), Some("origin"), None),
            expected,
            "{entries:?}"
        );
    }
}

/// A bare push with no repository named reads the remote from branch,
/// push default and origin.
#[test]
fn configured_push_intent_resolves_the_default_remote() {
    for (entries, expected) in [
        (
            vec![
                ("branch.main.pushremote", "upstream"),
                ("remote.upstream.push", "+main"),
            ],
            PushIntent::Force,
        ),
        (
            vec![
                ("remote.pushdefault", "upstream"),
                ("remote.upstream.push", ":main"),
            ],
            PushIntent::Delete,
        ),
        (
            vec![
                ("branch.main.remote", "origin"),
                ("remote.origin.mirror", "true"),
            ],
            PushIntent::Force,
        ),
        (
            vec![
                ("branch.main.remote", "origin"),
                ("remote.upstream.push", "+main"),
            ],
            PushIntent::NotForce,
        ),
        (
            vec![("remote.upstream.push", "+main")],
            PushIntent::NotForce,
        ),
    ] {
        assert_eq!(
            configured_push_intent(&snapshot(entries.as_slice()), None, Some("main")),
            expected,
            "{entries:?}"
        );
    }
}

/// The repository a bare push names is the one whose configuration is read.
#[test]
fn a_push_region_names_its_repository() {
    assert_eq!(
        push_repository(words(&["origin"]).as_slice()),
        Some(String::from("origin"))
    );
    assert_eq!(
        push_repository(words(&["--repo", "origin"]).as_slice()),
        Some(String::from("origin"))
    );
    assert_eq!(push_repository(words(&[]).as_slice()), None);
}

/// Only the exact branch ref is protected:
///  longer names,
///  other namespaces and look-alike branch names pass.
#[test]
fn only_the_exact_main_ref_is_protected() {
    assert!(targets_the_protected_branch(&[String::from(PROTECTED_REF)]));
    assert!(targets_the_protected_branch(&[
        String::from("refs/heads/other"),
        String::from(PROTECTED_REF),
    ]));
    for target in [
        "refs/heads/maintenance",
        "refs/heads/fix/main",
        "refs/tags/main",
        "refs/tags/maintenance",
        "refs/heads/other",
    ] {
        assert!(
            !targets_the_protected_branch(&[String::from(target)]),
            "{target}"
        );
    }
    assert!(!targets_the_protected_branch(&[]));
    assert!(deletes_the_protected_branch(&[String::from(PROTECTED_REF)]));
    assert!(!deletes_the_protected_branch(&[String::from(
        "refs/heads/maintenance"
    )]));
    assert!(!deletes_the_protected_branch(&[]));
}

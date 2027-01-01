//! Controls for the destination rules that need no repository:
//! the refspec judgement against local ref names.

use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_by_push_default::tracking_ref_of_push;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::Destination;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::NamedPush;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use std::path::Path;

/// Names as the owned strings the judgement takes.
fn owned(names: &[&str]) -> Vec<String> {
    return names
        .iter()
        .map(|name| {
            return (*name).to_owned();
        })
        .collect();
}

/// The refs the branch `feature` is sent to under `refspecs`,
/// with the other local branches `main` and `other`.
fn judged(refspecs: &[&str]) -> Judged {
    let locals = owned(&["refs/heads/feature", "refs/heads/main", "refs/heads/other"]);
    return judge("refs/heads/feature", "origin", &owned(refspecs), &locals);
}

/// A refspec of a form that depends on more than local ref names is declined,
/// never guessed.
#[test]
fn a_refspec_form_that_needs_more_than_ref_names_is_not_interpreted() {
    for text in [
        "HEAD",
        "feature:review",
        ":",
        "+:",
        "refs/heads/feature:",
        "refs/heads/*:refs/heads/fixed",
        "refs/heads/a*b*:refs/heads/*",
        "refs/heads/x:review",
    ] {
        assert_eq!(judged(&[text]), Judged::Unjudged(text.to_owned()), "{text}");
    }
}

/// A star on each side maps the captured text;
/// a pattern without a remote side keeps the name.
#[test]
fn a_pattern_maps_the_captured_text_to_the_remote_side() {
    assert_eq!(
        judged(&["refs/heads/*:refs/heads/mirror/*"]),
        Judged::Targets(owned(&["refs/heads/mirror/feature"]))
    );
    assert_eq!(
        judged(&["+refs/heads/f*:refs/x/*"]),
        Judged::Targets(owned(&["refs/x/eature"]))
    );
    assert_eq!(
        judged(&["refs/heads/*"]),
        Judged::Targets(owned(&["refs/heads/feature"]))
    );
}

/// An explicit refspec takes its destination before any pattern,
/// whatever their order in the configuration.
#[test]
fn an_explicit_refspec_beats_a_pattern_for_a_destination() {
    for refspecs in [
        [
            "refs/heads/*:refs/heads/*",
            "refs/heads/other:refs/heads/feature",
        ],
        [
            "refs/heads/other:refs/heads/feature",
            "refs/heads/*:refs/heads/*",
        ],
    ] {
        assert_eq!(
            judged(&refspecs),
            Judged::Targets(Vec::new()),
            "{refspecs:?}"
        );
    }
}

/// Two explicit sources for one destination and a source that is no ref refuse the whole push.
#[test]
fn explicit_refspecs_that_collide_or_name_a_missing_ref_refuse_the_push() {
    assert!(
        matches!(judged(&["refs/heads/feature:refs/heads/r", "refs/heads/other:refs/heads/r"]), Judged::Refused(reason) if reason.contains("refs/heads/r"))
    );
    assert!(
        matches!(judged(&["refs/heads/feature", "refs/heads/gone"]), Judged::Refused(reason) if reason.contains("refs/heads/gone"))
    );
}

/// A negative refspec removes the destinations it matches,
/// exactly or by pattern.
#[test]
fn a_negative_refspec_removes_matching_destinations() {
    assert_eq!(
        judged(&["refs/heads/*:refs/heads/*", "^refs/heads/feature"]),
        Judged::Targets(Vec::new())
    );
    assert_eq!(
        judged(&["refs/heads/*:refs/heads/*", "^refs/heads/f*"]),
        Judged::Targets(Vec::new())
    );
    assert_eq!(
        judged(&["refs/heads/*:refs/heads/*", "^refs/heads/other"]),
        Judged::Targets(owned(&["refs/heads/feature"]))
    );
}

/// One source can go to several destinations,
/// as Git sends it.
#[test]
fn one_source_goes_to_each_of_its_destinations() {
    assert_eq!(
        judged(&["refs/heads/feature:refs/a", "refs/heads/feature:refs/b"]),
        Judged::Targets(owned(&["refs/a", "refs/b"]))
    );
}

/// The coordinator's Git for a fixture repository,
/// with the environment the other push controls give it.
fn push_git(root: &Path) -> PushGit {
    let mut environment: Vec<(OsString, OsString)> = [
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@example.invalid"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@example.invalid"),
    ]
    .iter()
    .map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    })
    .collect();
    environment.extend(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment());
    return PushGit {
        global_prefix: Vec::new(),
        real_git: std::path::PathBuf::from("/usr/bin/git"),
        cwd: root.to_path_buf(),
        environment,
        lfs: false,
    };
}

/// What:
///  The destination the two settings that reach the branch's upstream name,
///  for a branch whose upstream bears another name.
/// Why:
///   The reconcile merges the tip of the branch a rejected push targeted,
///  and under `simple` the branch now goes to its own name while `upstream` goes to the branch it tracks;
///  a destination read the old way named the tracked branch under the default setting.
#[test]
fn a_differently_named_upstream_is_the_branchs_own_name_under_the_default_setting() {
    let root = fixture("destination-renamed-upstream");
    git(&root, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &root,
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        &root,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/repo.git",
        ],
    );
    git(&root, &["config", "branch.feature.remote", "origin"]);
    git(
        &root,
        &["config", "branch.feature.merge", "refs/heads/main"],
    );
    let context = push_git(&root);
    assert_eq!(
        read_destination(&context, "refs/heads/feature").expect("a read of the settings"),
        Some(Destination {
            remote: String::from("origin"),
            merge_ref: String::from("refs/heads/feature"),
        }),
        "`push.default` is unset, so the branch goes to its own name on `origin`, the remote it tracks"
    );
    git(&root, &["config", "push.default", "upstream"]);
    let named = read_destination(&context, "refs/heads/feature").expect("a read of the settings");
    assert_eq!(
        named,
        Some(Destination {
            remote: String::from("origin"),
            merge_ref: String::from("refs/heads/main"),
        }),
        "`upstream` pushes to the branch it tracks"
    );
    remove(&root);
}

/// What:
///  A branch following another name on a remote that is not `origin`,
///  with no push remote set by the person,
///  has the skip note for a push,
///  no destination for the reconcile,
///  and no destination tracking reference for publication,
///  held push and blocked-commit questions.
/// Why:
///  Every reader of the destination must answer as the push does;
///  otherwise a held push or a blocked-commit line would name a remote-tracking ref the push never updates.
#[test]
fn a_branch_following_another_name_on_another_remote_has_no_push_destination() {
    let root = fixture("destination-followed-elsewhere");
    git(&root, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &root,
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        &root,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/origin.git",
        ],
    );
    git(
        &root,
        &[
            "remote",
            "add",
            "upstream",
            "https://example.invalid/upstream.git",
        ],
    );
    git(&root, &["config", "branch.feature.remote", "upstream"]);
    git(
        &root,
        &["config", "branch.feature.merge", "refs/heads/main"],
    );
    let context = push_git(&root);
    let skipped_named: NamedPush =
        named_push(&context, "refs/heads/feature").expect("the settings read");
    match &skipped_named {
        NamedPush::Skip(note) => {
            for needle in [
                "upstream",
                "commit was not sent",
                "git push -- origin feature",
                "branch.feature.pushRemote",
                "push.default",
            ] {
                assert!(note.contains(needle), "the note names {needle}: {note}");
            }
        }
        other => panic!("expected a skip, got {other:?}"),
    }
    assert_eq!(
        read_destination(&context, "refs/heads/feature").expect("the settings read"),
        None,
        "the reconcile has no destination to fetch from"
    );
    let skipped_settings = read_push_settings(&context, "refs/heads/feature")
        .expect("the settings read")
        .expect("the branch has settings");
    assert_eq!(
        tracking_ref_of_push("refs/heads/feature", &skipped_settings),
        None,
        "publication, held pushes and blocked commits ask about no destination"
    );
    git(&root, &["config", "branch.feature.pushRemote", "origin"]);
    let chosen_named: NamedPush =
        named_push(&context, "refs/heads/feature").expect("the settings read");
    assert_eq!(
        chosen_named,
        NamedPush::Push {
            remote: String::from("origin"),
            targets: vec![String::from("refs/heads/feature")],
        },
        "a push remote chosen by the person receives the branch under its own name"
    );
    let chosen_settings = read_push_settings(&context, "refs/heads/feature")
        .expect("the settings read")
        .expect("the branch has settings");
    assert_eq!(
        tracking_ref_of_push("refs/heads/feature", &chosen_settings),
        Some(String::from("origin/feature")),
        "the destination tracking reference follows the chosen push remote"
    );
    remove(&root);
}

/// What the decision table expects one configuration to name as the destination.
/// Why:
///  The table pins every setting on one line each,
///  including the settings whose answer stays as it was before a differently named upstream was pushed.
enum ExpectedDestination {
    /// The remote-tracking ref of the push the mode names.
    Push(&'static str),
    /// The plain matching push.
    Matching,
    /// A skip whose note says why.
    Skip(&'static str),
}

/// One row of the destination decision table.
struct DestinationRow {
    /// Test-name part.
    name: &'static str,
    /// The local branch this row pushes,
    /// as its short name.
    branch: &'static str,
    /// Git arguments,
    /// after `git`,
    /// that write this row's settings.
    settings: &'static [&'static [&'static str]],
    /// The answer expected for the branch under these settings.
    expected: ExpectedDestination,
    /// The ref the reconcile reads as the destination,
    /// or nothing when the settings name none.
    destination: Option<&'static str>,
}

/// The decision table of the destination for a branch whose upstream bears another name.
const DESTINATION_ROWS: &[DestinationRow] = &[
    DestinationRow {
        name: "push.default-unset",
        branch: "feature",
        settings: &[],
        expected: ExpectedDestination::Push("refs/heads/feature"),
        destination: Some("refs/heads/feature"),
    },
    DestinationRow {
        name: "push.default-simple",
        branch: "feature",
        settings: &[&["config", "push.default", "simple"]],
        expected: ExpectedDestination::Push("refs/heads/feature"),
        destination: Some("refs/heads/feature"),
    },
    DestinationRow {
        name: "push.default-upstream",
        branch: "feature",
        settings: &[&["config", "push.default", "upstream"]],
        expected: ExpectedDestination::Push("refs/heads/main"),
        destination: Some("refs/heads/main"),
    },
    DestinationRow {
        name: "push.default-nothing",
        branch: "feature",
        settings: &[&["config", "push.default", "nothing"]],
        expected: ExpectedDestination::Skip("`push.default` is `nothing`"),
        destination: None,
    },
    DestinationRow {
        name: "push.default-current",
        branch: "feature",
        settings: &[&["config", "push.default", "current"]],
        expected: ExpectedDestination::Push("refs/heads/feature"),
        destination: Some("refs/heads/feature"),
    },
    DestinationRow {
        name: "push.default-matching",
        branch: "feature",
        settings: &[&["config", "push.default", "matching"]],
        expected: ExpectedDestination::Matching,
        destination: None,
    },
    DestinationRow {
        name: "remote-push-refspec",
        branch: "feature",
        settings: &[&[
            "config",
            "remote.origin.push",
            "refs/heads/feature:refs/heads/review",
        ]],
        expected: ExpectedDestination::Push("refs/heads/review"),
        destination: None,
    },
    DestinationRow {
        name: "mirror",
        branch: "feature",
        settings: &[&["config", "remote.origin.mirror", "true"]],
        expected: ExpectedDestination::Skip("remote.origin.mirror"),
        destination: None,
    },
    DestinationRow {
        name: "remote-dot",
        branch: "feature",
        settings: &[&["config", "branch.feature.remote", "."]],
        expected: ExpectedDestination::Skip("no remote to push to"),
        destination: None,
    },
    DestinationRow {
        name: "several-merge-values",
        branch: "feature",
        settings: &[&[
            "config",
            "--add",
            "branch.feature.merge",
            "refs/heads/release",
        ]],
        expected: ExpectedDestination::Skip("has 2 values"),
        destination: None,
    },
    DestinationRow {
        name: "merge-is-not-a-full-ref",
        branch: "feature",
        settings: &[&["config", "branch.feature.merge", "main"]],
        expected: ExpectedDestination::Skip("not a branch under `refs/heads`"),
        destination: None,
    },
    DestinationRow {
        name: "branch-named-default-follows-another",
        branch: "main",
        settings: &[
            &["config", "branch.main.remote", "origin"],
            &["config", "branch.main.merge", "refs/heads/release/main"],
        ],
        expected: ExpectedDestination::Skip("default branch"),
        destination: None,
    },
];

/// What:
///  The destination decision table for a branch whose upstream bears another name,
///  one row per setting.
/// Why:
///  `simple`,
///  and the setting left unset,
///  send the branch to its own name on `origin`,
///  the remote it tracks,
///  or on a push remote the person chose,
///  while every other setting keeps the answer it had;
///  the rows that pin an unchanged answer catch an edit that changes one with the rule.
#[test]
fn push_destination_decision_table_for_a_differently_named_upstream() {
    let root = fixture("destination-decision-table");
    git(&root, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &root,
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        &root,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/repo.git",
        ],
    );
    git(&root, &["config", "branch.feature.remote", "origin"]);
    git(
        &root,
        &["config", "branch.feature.merge", "refs/heads/main"],
    );
    git(&root, &["branch", "feature"]);
    let nothing_set: Vec<u8> = std::fs::read(root.join(".git").join("config"))
        .expect("the configuration with only the branch's upstream");
    let context = push_git(&root);
    for row in DESTINATION_ROWS {
        std::fs::write(root.join(".git").join("config"), &nothing_set)
            .expect("the configuration of a repository with one upstream");
        for setting in row.settings {
            git(&root, *setting);
        }
        let branch_ref: String = format!("refs/heads/{}", row.branch);
        let named: NamedPush =
            named_push(&context, branch_ref.as_str()).expect("the settings read");
        let destination: Option<Destination> =
            read_destination(&context, branch_ref.as_str()).expect("the settings read");
        match row.expected {
            ExpectedDestination::Push(target) => {
                assert_eq!(
                    named,
                    NamedPush::Push {
                        remote: String::from("origin"),
                        targets: vec![String::from(target)],
                    },
                    "{}",
                    row.name
                );
            }
            ExpectedDestination::Matching => {
                assert_eq!(
                    named,
                    NamedPush::Matching {
                        remote: String::from("origin"),
                    },
                    "{}",
                    row.name
                );
            }
            ExpectedDestination::Skip(needle) => match &named {
                NamedPush::Skip(note) => {
                    assert!(note.contains(needle), "{}: {note}", row.name);
                }
                other => panic!("{}: expected a skip, got {other:?}", row.name),
            },
        }
        let expected_destination: Option<Destination> = row.destination.map(|merge_ref| {
            return Destination {
                remote: String::from("origin"),
                merge_ref: String::from(merge_ref),
            };
        });
        assert_eq!(destination, expected_destination, "{}", row.name);
    }
    remove(&root);
}

/// What:
///  The awaited faces of the destination read answer what the synchronous faces answer,
/// for each shape of the configuration.
/// Why:
///   The landing round's push names both sides of itself as a task,
/// and a difference between the faces would be a push of one branch to a place a plain `git push` never goes.
#[test]
fn the_awaited_reads_answer_what_the_synchronous_reads_answer() {
    let root = fixture("destination-awaiting-same-answer");
    git(&root, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &root,
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        &root,
        &[
            "remote",
            "add",
            "origin",
            "https://example.invalid/repo.git",
        ],
    );
    let context = push_git(&root);
    // Each shape is written over the configuration of the repository before it, so the file of a repository with
    //  nothing set is kept and put back.
    let nothing_set: Vec<u8> = std::fs::read(root.join(".git").join("config"))
        .expect("the configuration of a new repository");
    let settings: [&[(&str, &str)]; 6] = [
        &[],
        &[
            ("branch.main.remote", "origin"),
            ("branch.main.merge", "refs/heads/main"),
        ],
        &[("remote.origin.push", "refs/heads/main:refs/heads/other")],
        &[("remote.origin.mirror", "true")],
        &[("push.default", "matching")],
        &[
            ("branch.main.remote", "origin"),
            ("branch.main.merge", "refs/heads/main"),
            ("branch.main.merge", "refs/heads/main2"),
        ],
    ];
    for configuration in settings {
        std::fs::write(root.join(".git").join("config"), &nothing_set)
            .expect("a configuration with nothing set");
        for (key, value) in configuration {
            git(&root, &["config", key, value]);
        }
        let named = named_push(&context, "refs/heads/main");
        let (awaited, _ticks): (Result<NamedPush, SingleFlightError>, u32) =
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside(named_push_awaiting(
                &context,
                "refs/heads/main",
            ));
        assert_eq!(
            format!("{awaited:?}"),
            format!("{named:?}"),
            "{configuration:?}"
        );
        let destination = read_destination(&context, "refs/heads/main");
        let (awaited_destination, _destination_ticks): (
            Result<Option<Destination>, SingleFlightError>,
            u32,
        ) = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside(read_destination_awaiting(
            &context,
            "refs/heads/main",
        ));
        assert_eq!(
            format!("{awaited_destination:?}"),
            format!("{destination:?}"),
            "{configuration:?}"
        );
    }
    remove(&root);
}

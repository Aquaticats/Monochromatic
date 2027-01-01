//! Controls that the service never pushes where a plain `git push` of the same branch would not.
//! Each case compares the service's push with the plan real Git (`git push --dry-run --porcelain`) makes for the branch
//! checked out,
//! in disposable repositories with a local bare remote.

use super::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_awaiting::push_once;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::{
    Path,
    PathBuf,
};

/// The branch every case publishes.
const BRANCH: &str = "feature";

/// The full ref name of `BRANCH`.
const BRANCH_REF: &str = "refs/heads/feature";

/// A bare remote and a repository with `feature` checked out and one commit of it not yet published.
struct Rig {
    /// Fixture root,
    /// removed when the test ends.
    root: PathBuf,
    /// The bare remote named `origin`.
    remote: PathBuf,
    /// The repository whose branch is published.
    repo: PathBuf,
    /// The commit of `feature` that is not yet published.
    landed: String,
}

/// Environment of every Git child of the service in these fixtures.
fn fixture_environment() -> Vec<(OsString, OsString)> {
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
    return environment;
}

/// The service's Git for a repository at `root`.
fn push_git(root: &Path) -> PushGit {
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from("/usr/bin/git"),
        cwd: root.to_path_buf(),
        environment: fixture_environment(),
        lfs: false,
    };
}

/// Create the remote with `main`,
/// `release` and `other`,
/// and the repository on `feature` with an unpublished commit.
/// `feature` tracks `origin/main`;
/// no `push.default` is set.
fn rig(name: &str) -> Rig {
    let root = fixture(name);
    let remote = root.join("remote.git");
    let repo = root.join("repo");
    git(
        &root,
        &[
            "init",
            "--bare",
            "--quiet",
            "--initial-branch=main",
            "remote.git",
        ],
    );
    git(&root, &["init", "--quiet", "--initial-branch=main", "repo"]);
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=seed"],
    );
    git(
        &repo,
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    git(
        &repo,
        &["push", "--quiet", "origin", "main:main", "main:release"],
    );
    git(&repo, &["fetch", "--quiet", "origin"]);
    git(&repo, &["branch", "--quiet", "other"]);
    git(
        &repo,
        &[
            "switch",
            "--quiet",
            "--create",
            BRANCH,
            "--track",
            "origin/main",
        ],
    );
    git(
        &repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=feature work",
        ],
    );
    let landed = String::from_utf8_lossy(&git(&repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
    return Rig {
        root,
        remote,
        repo,
        landed,
    };
}

/// Every ref of the bare remote with its object,
/// so a test can show what a push changed.
fn remote_refs(remote: &Path) -> BTreeMap<String, String> {
    let listing = String::from_utf8_lossy(
        &git(
            remote,
            &["for-each-ref", "--format=%(refname) %(objectname)"],
        )
        .stdout,
    )
    .into_owned();
    return listing
        .lines()
        .filter_map(|line| {
            return line.split_once(' ').map(|(name, object)| {
                return (name.to_owned(), object.to_owned());
            });
        })
        .collect();
}

/// What a plain `git push` of the checked-out branch would do,
/// according to real Git.
struct GitPlan {
    /// Whether Git refused before updating anything.
    refused: bool,
    /// Remote refs that receive the branch (a `HEAD` source counts as the checked-out branch).
    destinations: BTreeSet<String>,
}

/// Ask real Git what `git push origin` would send for the branch checked out in `repo`,
/// without sending it.
fn git_plan(repo: &Path) -> GitPlan {
    let output = git_output(repo, &["push", "--dry-run", "--porcelain", "origin"]);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut destinations: BTreeSet<String> = BTreeSet::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 3 {
            continue;
        }
        let Some((source, destination)) = fields[1].split_once(':') else {
            continue;
        };
        if source == BRANCH_REF || source == "HEAD" {
            destinations.insert(destination.to_owned());
        }
    }
    return GitPlan {
        refused: !output.status.success(),
        destinations,
    };
}

/// Run the service's push of `feature` and return the result with the terminal text it printed.
fn service_push(rig: &Rig) -> (AutoPushResult, String) {
    return service_push_of(rig, rig.landed.as_str());
}

/// Run the service's push of `branch_ref` in `repo` and return its result with the terminal text it printed.
fn service_push_of_branch_in(
    repo: &Path,
    branch_ref: &str,
    landed: &str,
) -> (AutoPushResult, String) {
    let mut err: Vec<u8> = Vec::new();
    let result =
        push_once(&push_git(repo), branch_ref, landed, &[], &[], &mut err, crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery::settle_failed_merge_on_a_task).expect("the push runs");
    return (result, String::from_utf8_lossy(&err).into_owned());
}

/// Run the service's push of `feature` in `repo` and return its result with the terminal text it printed.
fn service_push_in(
    repo: &Path,
    landed: &str,
) -> (AutoPushResult, String) {
    return service_push_of_branch_in(repo, BRANCH_REF, landed);
}

/// `service_push` for the commit `landed`,
/// which a case that commits again names itself.
fn service_push_of(
    rig: &Rig,
    landed: &str,
) -> (AutoPushResult, String) {
    return service_push_in(rig.repo.as_path(), landed);
}

/// The commit `HEAD` names in `repo`.
fn head_of(repo: &Path) -> String {
    return String::from_utf8_lossy(&git(repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
}

/// Publish `feature` to the remote,
/// so that a matching push carries it,
/// and commit again on it.
/// Gives the commit that is now unpublished.
fn publish_feature_and_commit_again(rig: &Rig) -> String {
    git(
        &rig.repo,
        &["push", "--quiet", "origin", &format!("{BRANCH}:{BRANCH}")],
    );
    git(
        &rig.repo,
        &["commit", "--quiet", "--allow-empty", "--message=later work"],
    );
    return head_of(rig.repo.as_path());
}

/// Move `main` on the remote only,
/// so that the local `main` a matching push also carries cannot fast-forward it.
fn move_main_on_the_remote_only(rig: &Rig) {
    move_main_on_the_remote_at(rig, "origin");
}

/// `move_main_on_the_remote_only` for the remote `at`,
/// named as a `git push` argument.
fn move_main_on_the_remote_at(
    rig: &Rig,
    at: &str,
) {
    git(
        &rig.repo,
        &["switch", "--quiet", "--create", "moved", "main"],
    );
    git(
        &rig.repo,
        &["commit", "--quiet", "--allow-empty", "--message=moved"],
    );
    git(&rig.repo, &["push", "--quiet", at, "moved:main"]);
    git(&rig.repo, &["switch", "--quiet", BRANCH]);
}

/// A clone of the remote that publishes one commit of its own on `branch`,
/// so the repository's copy of that branch can no longer fast-forward it.
fn move_the_remote_branch_on(
    rig: &Rig,
    branch: &str,
) {
    move_the_remote_branch_on_at(rig, rig.remote.as_path(), branch);
}

/// `move_the_remote_branch_on` for the remote at `at`.
fn move_the_remote_branch_on_at(
    rig: &Rig,
    at: &Path,
    branch: &str,
) {
    let elsewhere: PathBuf = rig.root.join(format!("elsewhere-{branch}"));
    git(
        &rig.root,
        &[
            "clone",
            "--quiet",
            at.to_str().expect("utf-8"),
            elsewhere.to_str().expect("utf-8"),
        ],
    );
    git(&elsewhere, &["config", "user.name", "Elsewhere"]);
    git(
        &elsewhere,
        &["config", "user.email", "elsewhere@example.invalid"],
    );
    // A remote that has no such branch yet gets one of its own from the branch the clone checked out.
    let tracked: String = format!("origin/{branch}");
    let present: bool = git_output(
        &elsewhere,
        &["rev-parse", "--verify", "--quiet", tracked.as_str()],
    )
    .status
    .success();
    match present {
        true => git(
            &elsewhere,
            &[
                "switch",
                "--quiet",
                "--create",
                branch,
                "--track",
                tracked.as_str(),
            ],
        ),
        false => git(&elsewhere, &["switch", "--quiet", "--create", branch]),
    };
    git(
        &elsewhere,
        &["commit", "--quiet", "--allow-empty", "--message=elsewhere"],
    );
    git(&elsewhere, &["push", "--quiet", "origin", branch]);
}

/// The remote refs a push changed,
/// with what they hold now.
fn changed_refs(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    return after
        .iter()
        .filter(|(name, object)| {
            return before.get(*name) != Some(*object);
        })
        .map(|(name, object)| {
            return (name.clone(), object.clone());
        })
        .collect();
}

/// Give `feature` the two upstreams `main` and `release`,
/// as `git config --add` does.
fn track_two_branches(rig: &Rig) {
    git(
        &rig.repo,
        &[
            "config",
            "--add",
            "branch.feature.merge",
            "refs/heads/release",
        ],
    );
}

/// Under `simple` and `upstream` Git refuses a branch with several upstream branches before it updates anything;
/// the first upstream still resolves,
/// which is why the service's upstream query alone does not show the refusal.
#[test]
fn several_upstream_branches_are_refused_where_git_refuses() {
    for mode in ["simple", "upstream", "tracking"] {
        let rig = rig(&format!("aps-two-merges-{mode}"));
        track_two_branches(&rig);
        git(&rig.repo, &["config", "push.default", mode]);
        let upstream = git_output(
            &rig.repo,
            &["rev-parse", "--abbrev-ref", "feature@{upstream}"],
        );
        assert!(
            upstream.status.success(),
            "{mode}: the first upstream resolves, so the query alone is not a refusal"
        );
        let plan = git_plan(&rig.repo);
        assert!(
            plan.refused && plan.destinations.is_empty(),
            "{mode}: Git refuses"
        );
        let before = remote_refs(&rig.remote);
        let (result, err) = service_push(&rig);
        assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{mode}: {err}");
        assert_eq!(result.exit_code, 0, "{mode}: {err}");
        assert_eq!(
            remote_refs(&rig.remote),
            before,
            "{mode}: neither upstream branch moved"
        );
        for needle in [BRANCH, "branch.feature.merge", mode] {
            assert!(
                result.shown.contains(needle),
                "{mode}: the note names {needle}: {}",
                result.shown
            );
        }
        remove(&rig.root);
    }
}

/// `current` never asks for the upstream,
/// so several of them are no obstacle:
/// the branch goes to its own name.
#[test]
fn several_upstream_branches_do_not_stop_a_current_push() {
    let rig = rig("aps-two-merges-current");
    track_two_branches(&rig);
    git(&rig.repo, &["config", "push.default", "current"]);
    assert_eq!(
        git_plan(&rig.repo).destinations,
        BTreeSet::from([BRANCH_REF.to_owned()])
    );
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(
        changed_refs(&before, &remote_refs(&rig.remote)),
        BTreeMap::from([(BRANCH_REF.to_owned(), rig.landed.clone())])
    );
    remove(&rig.root);
}

/// One configuration of `remote.origin.push` and whether the service must send exactly what Git does.
struct RefspecCase {
    /// Test-name part.
    name: &'static str,
    /// The values of `remote.origin.push`,
    /// in order.
    refspecs: &'static [&'static str],
    /// Whether the service must publish exactly Git's destinations;
    /// otherwise it may publish fewer,
    /// never more.
    exact: bool,
}

/// The configurations compared with real Git.
const REFSPEC_CASES: &[RefspecCase] = &[
    RefspecCase {
        name: "two-sources-one-destination",
        refspecs: &[
            "refs/heads/feature:refs/heads/review",
            "refs/heads/other:refs/heads/review",
        ],
        exact: true,
    },
    RefspecCase {
        name: "a-source-that-does-not-exist",
        refspecs: &[
            "refs/heads/feature:refs/heads/review",
            "refs/heads/gone:refs/heads/gone",
        ],
        exact: true,
    },
    RefspecCase {
        name: "a-pattern-loses-to-an-explicit-refspec",
        refspecs: &[
            "refs/heads/*:refs/heads/*",
            "refs/heads/other:refs/heads/feature",
        ],
        exact: true,
    },
    RefspecCase {
        name: "an-explicit-refspec-before-a-pattern",
        refspecs: &[
            "refs/heads/other:refs/heads/feature",
            "refs/heads/*:refs/heads/*",
        ],
        exact: true,
    },
    RefspecCase {
        name: "two-patterns-first-wins",
        refspecs: &["refs/heads/f*:refs/heads/x/*", "refs/heads/*:refs/heads/*"],
        exact: true,
    },
    RefspecCase {
        name: "one-source-two-destinations",
        refspecs: &[
            "refs/heads/feature:refs/heads/a",
            "refs/heads/feature:refs/heads/b",
        ],
        exact: true,
    },
    RefspecCase {
        name: "a-negative-refspec-excludes-the-destination",
        refspecs: &["refs/heads/*:refs/heads/*", "^refs/heads/feature"],
        exact: true,
    },
    RefspecCase {
        name: "a-glob-to-another-namespace",
        refspecs: &["refs/heads/*:refs/heads/mirror/*"],
        exact: true,
    },
    RefspecCase {
        name: "a-refspec-without-a-destination",
        refspecs: &["refs/heads/feature"],
        exact: true,
    },
    RefspecCase {
        name: "a-pattern-without-a-remote-side",
        refspecs: &["refs/heads/*"],
        exact: true,
    },
    RefspecCase {
        name: "a-forced-explicit-refspec",
        refspecs: &["+refs/heads/feature:refs/heads/review"],
        exact: true,
    },
    RefspecCase {
        name: "the-checked-out-branch-by-name-head",
        refspecs: &["HEAD"],
        exact: false,
    },
    RefspecCase {
        name: "a-short-source-name",
        refspecs: &["feature:review"],
        exact: false,
    },
    RefspecCase {
        name: "matching-refspec",
        refspecs: &[":"],
        exact: false,
    },
];

/// What:
///  The service publishes `feature` to the destinations real Git does for the configuration of `case`,
///  and to no other,
/// or says why not.
/// Why:
///  One control per configuration:
/// each one builds its own rig and starts real Git several times,
/// which took the whole table 83.0 s in one
///  control on 2026-11-09 while the host ran at a load average of 76 and the control timed out at the runner's
///  five-minute limit inside a suite.
/// The table itself stays one list,
/// so no case can be forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const case of cases) test(case.name, () => oneRefspecConfiguration(case));
/// ```
fn a_refspec_configuration_is_sent_where_git_sends_it(case: &RefspecCase) {
    let rig = rig(&format!("aps-refspec-{}", case.name));
    for refspec in case.refspecs {
        git(
            &rig.repo,
            &["config", "--add", "remote.origin.push", refspec],
        );
    }
    let plan = git_plan(&rig.repo);
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    let published: BTreeSet<String> = changed_refs(&before, &remote_refs(&rig.remote))
        .keys()
        .cloned()
        .collect();
    assert!(
        published.is_subset(&plan.destinations),
        "{}: published {published:?}, Git sends {:?} (refused: {}): {err}",
        case.name,
        plan.destinations,
        plan.refused
    );
    for destination in &published {
        assert_eq!(
            remote_refs(&rig.remote).get(destination),
            Some(&rig.landed),
            "{}: {destination}",
            case.name
        );
    }
    if case.exact {
        assert_eq!(published, plan.destinations, "{}: {err}", case.name);
    }
    if published.is_empty() {
        assert_eq!(
            result.outcome,
            AutoPushOutcome::Skipped,
            "{}: {err}",
            case.name
        );
        assert!(
            !result.shown.is_empty() && err.contains(&result.shown),
            "{}: a skip says why: {err}",
            case.name
        );
    } else {
        assert_eq!(
            result.outcome,
            AutoPushOutcome::Pushed,
            "{}: {err}",
            case.name
        );
    }
    remove(&rig.root);
}

/// The case of `REFSPEC_CASES` called `name`.
fn case(name: &str) -> &'static RefspecCase {
    return REFSPEC_CASES
        .iter()
        .find(|case| {
            return case.name == name;
        })
        .unwrap_or_else(|| panic!("no refspec case called {name}"));
}

/// Two sources for one destination:
/// Git sends the last one,
/// and the service sends that one and no other.
#[test]
fn a_refspec_two_sources_one_destination_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("two-sources-one-destination"));
}

/// A source that does not exist is refused by Git and sent by nobody,
/// while the source beside it is sent.
#[test]
fn a_refspec_a_source_that_does_not_exist_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-source-that-does-not-exist"));
}

/// A pattern loses to an explicit refspec that names the destination.
#[test]
fn a_refspec_a_pattern_loses_to_an_explicit_refspec_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case(
        "a-pattern-loses-to-an-explicit-refspec",
    ));
}

/// An explicit refspec before a pattern decides the destination,
/// whatever the order suggests.
#[test]
fn a_refspec_an_explicit_refspec_before_a_pattern_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case(
        "an-explicit-refspec-before-a-pattern",
    ));
}

/// Of two patterns the first decides,
/// as it does for Git.
#[test]
fn a_refspec_two_patterns_first_wins_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("two-patterns-first-wins"));
}

/// One source with two destinations goes to both.
#[test]
fn a_refspec_one_source_two_destinations_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("one-source-two-destinations"));
}

/// A negative refspec excludes the destination it names.
#[test]
fn a_refspec_a_negative_refspec_excludes_the_destination_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case(
        "a-negative-refspec-excludes-the-destination",
    ));
}

/// A glob to another namespace sends the branch there and nowhere else.
#[test]
fn a_refspec_a_glob_to_another_namespace_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-glob-to-another-namespace"));
}

/// A refspec without a destination is a configuration Git refuses,
/// so nothing is sent and the person is told why.
#[test]
fn a_refspec_a_refspec_without_a_destination_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-refspec-without-a-destination"));
}

/// A pattern without a remote side sends nothing,
/// as Git sends nothing.
#[test]
fn a_refspec_a_pattern_without_a_remote_side_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-pattern-without-a-remote-side"));
}

/// A forced explicit refspec sends the branch where it names.
#[test]
fn a_refspec_a_forced_explicit_refspec_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-forced-explicit-refspec"));
}

/// The checked-out branch by the name HEAD is sent where Git sends it.
#[test]
fn a_refspec_the_checked_out_branch_by_name_head_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("the-checked-out-branch-by-name-head"));
}

/// A short source name is sent where Git sends it.
#[test]
fn a_refspec_a_short_source_name_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("a-short-source-name"));
}

/// The matching refspec sends the branch,
/// as Git's matching push does.
#[test]
fn a_refspec_matching_refspec_is_sent_where_git_sends_it() {
    a_refspec_configuration_is_sent_where_git_sends_it(case("matching-refspec"));
}

/// A remote that cannot be asked is a failed push with Git's own words,
/// not a skip:
/// the person must learn the branch is unpublished.
#[test]
fn a_matching_push_to_an_unreachable_remote_fails_loudly() {
    let rig = rig("aps-matching-unreachable");
    git(
        &rig.repo,
        &["push", "--quiet", "--set-upstream", "origin", BRANCH],
    );
    git(&rig.repo, &["config", "push.default", "matching"]);
    let missing = rig.root.join("missing.git");
    git(
        &rig.repo,
        &[
            "config",
            "remote.origin.url",
            missing.to_str().expect("utf-8"),
        ],
    );
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Failed, "{err}");
    assert_ne!(result.exit_code, 0, "{err}");
    assert!(err.contains(PUSH_FAILED_NOTE), "{err}");
    assert_eq!(remote_refs(&rig.remote), before);
    remove(&rig.root);
}

/// A branch that tracks a local branch has the remote `.`;
/// there is nowhere to push,
/// and the note says so.
#[test]
fn a_branch_that_tracks_a_local_branch_is_skipped_with_a_note() {
    let rig = rig("aps-local-upstream");
    git(
        &rig.repo,
        &["branch", "--quiet", "--track", "topic", "main"],
    );
    let before = remote_refs(&rig.remote);
    let mut err: Vec<u8> = Vec::new();
    let result = push_once(
        &push_git(&rig.repo),
        "refs/heads/topic",
        &rig.landed,
        &[],
        &[],
        &mut err,
    crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery::settle_failed_merge_on_a_task)
    .expect("the push runs");
    let shown = String::from_utf8_lossy(&err).into_owned();
    assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{shown}");
    assert_eq!(result.exit_code, 0, "{shown}");
    assert!(
        result.shown.contains("topic") && result.shown.contains("no remote"),
        "{}",
        result.shown
    );
    assert!(shown.contains(&result.shown), "{shown}");
    assert_eq!(remote_refs(&rig.remote), before);
    remove(&rig.root);
}

/// Git refuses a branch pushed by name to a remote configured as a mirror ("--mirror can't be combined with refspecs"),
/// and a plain `git push` there mirrors every ref and deletes the remote's others,
/// which the service never does:
/// it skips with a note.
#[test]
fn a_mirror_remote_is_skipped_with_a_note() {
    let rig = rig("aps-mirror");
    git(&rig.repo, &["config", "remote.origin.mirror", "true"]);
    let by_name = git_output(
        &rig.repo,
        &[
            "push",
            "--dry-run",
            "origin",
            "refs/heads/feature:refs/heads/feature",
        ],
    );
    assert!(
        !by_name.status.success(),
        "Git refuses a branch pushed by name to a mirror"
    );
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert!(
        result.shown.contains("remote.origin.mirror") && result.shown.contains(BRANCH),
        "{}",
        result.shown
    );
    assert_eq!(remote_refs(&rig.remote), before);
    remove(&rig.root);
}

/// Give the local `other` branch a commit that the remote lacks,
/// so a plain matching push has a second branch to send.
fn advance_other(rig: &Rig) -> String {
    git(&rig.repo, &["push", "--quiet", "origin", "other:other"]);
    git(&rig.repo, &["switch", "--quiet", "other"]);
    git(
        &rig.repo,
        &["commit", "--quiet", "--allow-empty", "--message=other work"],
    );
    let tip = String::from_utf8_lossy(&git(&rig.repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
    git(&rig.repo, &["switch", "--quiet", BRANCH]);
    return tip;
}

/// Under `push.default=matching` the service runs the plain `git push <remote>` and lets Git match:
/// every local branch the remote also has is sent,
/// the recorded branch and its siblings alike,
/// exactly as Git's own dry run lists them.
#[test]
fn a_matching_push_sends_every_branch_the_remote_has() {
    let mut rig = rig("aps-matching-siblings");
    git(
        &rig.repo,
        &["push", "--quiet", "--set-upstream", "origin", BRANCH],
    );
    git(
        &rig.repo,
        &["commit", "--quiet", "--allow-empty", "--message=later work"],
    );
    rig.landed = String::from_utf8_lossy(&git(&rig.repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
    let other_tip = advance_other(&rig);
    git(&rig.repo, &["config", "push.default", "matching"]);
    let planned = git_output(&rig.repo, &["push", "--dry-run", "--porcelain", "origin"]);
    let planned_text = String::from_utf8_lossy(&planned.stdout).into_owned();
    assert!(
        planned_text.contains("refs/heads/other:refs/heads/other")
            && planned_text.contains("refs/heads/feature:refs/heads/feature"),
        "{planned_text}"
    );
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(
        changed_refs(&before, &remote_refs(&rig.remote)),
        BTreeMap::from([
            (BRANCH_REF.to_owned(), rig.landed.clone()),
            ("refs/heads/other".to_owned(), other_tip)
        ])
    );
    remove(&rig.root);
}

/// Git's matching skips a branch the remote lacks,
/// so a branch deleted on the remote stays deleted;
/// the owner accepts what Git does,
/// and the push of the branches the remote still has succeeds.
#[test]
fn a_matching_push_leaves_a_branch_the_remote_deleted_as_git_does() {
    let rig = rig("aps-matching-deleted");
    git(
        &rig.repo,
        &["push", "--quiet", "--set-upstream", "origin", BRANCH],
    );
    git(&rig.remote, &["update-ref", "-d", BRANCH_REF]);
    git(&rig.repo, &["config", "push.default", "matching"]);
    assert!(
        git_plan(&rig.repo).destinations.is_empty(),
        "Git itself does not send the branch"
    );
    let before = remote_refs(&rig.remote);
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(remote_refs(&rig.remote), before);
    remove(&rig.root);
}

/// What:
///  One matching push carries every branch the remote has,
/// so Git's exit status is the worst of them:
/// a sibling the remote refused leaves the recorded branch published and the status non-zero.
/// Why:
///  The repository is asked whether the recorded branch arrived,
/// and its answer decides the branch's fate,
///  so a published branch is not reported as a push that may not have arrived,
/// nor retried every ten seconds until it does.
///  Git's lines about the sibling stay in the report.
#[test]
fn a_matching_push_whose_sibling_the_remote_refused_still_publishes_the_branch() {
    let rig = rig("aps-matching-sibling-refused");
    let landed: String = publish_feature_and_commit_again(&rig);
    move_main_on_the_remote_only(&rig);
    git(&rig.repo, &["config", "push.default", "matching"]);
    let before: BTreeMap<String, String> = remote_refs(&rig.remote);
    let (result, err) = service_push_of(&rig, landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(&rig.remote).get(BRANCH_REF),
        Some(&landed),
        "the recorded branch is published"
    );
    assert!(
        result.shown.contains("rejected"),
        "Git's line about the sibling is kept: {}",
        result.shown
    );
    assert_eq!(
        remote_refs(&rig.remote).get("refs/heads/main"),
        before.get("refs/heads/main"),
        "the sibling is not moved by this push"
    );
    remove(&rig.root);
}

/// What:
///  A remote's push URL is where the push went,
/// so a branch the fetch URL holds proves nothing about it.
/// Why:
///  `remote.<name>.pushurl` can name another repository,
/// and a delivery is claimed only where the push went:
///  the fetch side holding the commit while the push side refused it is a failure,
/// with Git's words and the retry that publishes the branch.
#[test]
fn a_matching_push_whose_push_url_lacks_the_branch_is_a_failure() {
    let rig = rig("aps-matching-push-url-lacks");
    let landed: String = publish_feature_and_commit_again(&rig);
    // The fetch side holds the commit, which a question asked of it would take for a delivery.
    git(
        &rig.repo,
        &["push", "--quiet", "origin", &format!("{BRANCH}:{BRANCH}")],
    );
    // The push side has `feature` at a commit of its own, so the local branch cannot fast-forward it.
    let published: PathBuf = rig.root.join("published.git");
    git(
        &rig.root,
        &[
            "init",
            "--bare",
            "--quiet",
            "--initial-branch=main",
            "published.git",
        ],
    );
    git(
        &rig.repo,
        &[
            "push",
            "--quiet",
            published.to_str().expect("utf-8"),
            "main:main",
        ],
    );
    move_the_remote_branch_on_at(&rig, published.as_path(), BRANCH);
    git(&rig.repo, &["config", "push.default", "matching"]);
    git(
        &rig.repo,
        &[
            "config",
            "remote.origin.pushurl",
            published.to_str().expect("utf-8"),
        ],
    );
    let (result, err) = service_push_of(&rig, landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Failed, "{err}");
    assert_ne!(result.exit_code, 0, "{err}");
    assert!(err.contains(PUSH_FAILED_NOTE), "{err}");
    assert_ne!(
        remote_refs(&published).get(BRANCH_REF),
        Some(&landed),
        "the push side never received the branch"
    );
    remove(&rig.root);
}

/// What:
///  A branch whose push remote is a URL pushes to that URL,
/// so the delivery is asked of that URL.
/// Why:
///  Git accepts a URL where a remote name belongs and pushes to it,
/// and `git remote get-url` answers nothing for a URL,
/// so a question put only to a named remote's push URLs would leave the branch's arrival unproven
/// and its push retried although the URL holds the commit.
#[test]
fn a_matching_push_to_a_push_remote_that_is_a_url_still_publishes_the_branch() {
    let rig = rig("aps-matching-url-remote");
    let landed: String = publish_feature_and_commit_again(&rig);
    let published: PathBuf = rig.root.join("published.git");
    git(
        &rig.root,
        &[
            "init",
            "--bare",
            "--quiet",
            "--initial-branch=main",
            "published.git",
        ],
    );
    let at: &str = published.to_str().expect("utf-8");
    // The URL holds `feature` where the local branch can fast-forward it, so a matching push carries it.
    git(
        &rig.repo,
        &[
            "push",
            "--quiet",
            at,
            &format!("{BRANCH}~1:refs/heads/{BRANCH}"),
            "main:main",
        ],
    );
    // And `main` where the local one cannot, so the same push is refused for that sibling alone.
    move_main_on_the_remote_at(&rig, at);
    git(&rig.repo, &["config", "push.default", "matching"]);
    git(
        &rig.repo,
        &["config", &format!("branch.{BRANCH}.pushremote"), at],
    );
    let (result, err) = service_push_of(&rig, landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(&published).get(BRANCH_REF),
        Some(&landed),
        "the URL the push went to holds the branch"
    );
    assert!(
        result.shown.contains("rejected"),
        "Git's line about the sibling is kept: {}",
        result.shown
    );
    remove(&rig.root);
}

/// A matching push the remote refused for the recorded branch itself is the branch's failure,
/// with Git's words and the note that says the remote may or may not have taken it.
///  This is the answer a push whose branch did not arrive keeps,
/// so the retry that publishes it is planned.
#[test]
fn a_matching_push_the_remote_refused_for_the_recorded_branch_is_a_failure() {
    let rig = rig("aps-matching-recorded-refused");
    let landed: String = publish_feature_and_commit_again(&rig);
    move_the_remote_branch_on(&rig, BRANCH);
    git(&rig.repo, &["config", "push.default", "matching"]);
    let (result, err) = service_push_of(&rig, landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Failed, "{err}");
    assert_ne!(result.exit_code, 0, "{err}");
    assert!(err.contains(PUSH_FAILED_NOTE), "{err}");
    assert_ne!(
        remote_refs(&rig.remote).get(BRANCH_REF),
        Some(&landed),
        "the branch did not arrive"
    );
    remove(&rig.root);
}

/// With no branch in common Git does nothing and says so with a failure,
/// which the service reports as it is.
#[test]
fn a_matching_push_with_no_branch_in_common_fails_with_gits_words() {
    let rig = rig("aps-matching-nothing");
    git(
        &rig.repo,
        &["push", "--quiet", "--set-upstream", "origin", BRANCH],
    );
    git(&rig.repo, &["config", "push.default", "matching"]);
    for name in ["main", "release", BRANCH] {
        git(
            &rig.remote,
            &["update-ref", "-d", &format!("refs/heads/{name}")],
        );
    }
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Failed, "{err}");
    assert!(
        result.shown.contains("No refs in common"),
        "{}",
        result.shown
    );
    remove(&rig.root);
}

/// A second bare repository beside the rig's remote,
/// with `main` and `feature` pushed to it,
/// to serve as a push URL.
fn second_remote(
    rig: &Rig,
    name: &str,
) -> PathBuf {
    let path = rig.root.join(name);
    git(
        &rig.root,
        &["init", "--bare", "--quiet", "--initial-branch=main", name],
    );
    git(
        &rig.repo,
        &[
            "push",
            "--quiet",
            path.to_str().expect("utf-8"),
            "main:main",
            "feature:feature",
        ],
    );
    return path;
}

/// Plain `git push` follows the remote's push URL,
/// so under `matching` the branches of the push URL are updated and the fetch URL is not touched.
#[test]
fn a_matching_push_goes_to_the_push_url() {
    let mut rig = rig("aps-matching-pushurl");
    git(
        &rig.repo,
        &["push", "--quiet", "--set-upstream", "origin", BRANCH],
    );
    let published = second_remote(&rig, "published.git");
    git(
        &rig.repo,
        &["commit", "--quiet", "--allow-empty", "--message=later work"],
    );
    rig.landed = String::from_utf8_lossy(&git(&rig.repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
    git(&rig.repo, &["config", "push.default", "matching"]);
    git(
        &rig.repo,
        &[
            "config",
            "remote.origin.pushurl",
            published.to_str().expect("utf-8"),
        ],
    );
    let (before_fetch_side, before_push_side) = (remote_refs(&rig.remote), remote_refs(&published));
    let (result, err) = service_push(&rig);
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(
        remote_refs(&rig.remote),
        before_fetch_side,
        "the fetch URL is untouched"
    );
    assert_eq!(
        changed_refs(&before_push_side, &remote_refs(&published)),
        BTreeMap::from([(BRANCH_REF.to_owned(), rig.landed.clone())])
    );
    remove(&rig.root);
}

/// The bare remotes every case below may push to,
/// one per name,
/// beside the repository.
const REMOTE_NAMES: &[&str] = &["origin", "fork", "other"];

/// A repository with one bare remote per name in `REMOTE_NAMES`,
/// `main` published to each of them,
/// a `feature` branch made with no upstream
/// (as `git switch --create <name> --no-track` makes one),
/// and one commit of `feature` that nothing has published.
struct ThreeRemotes {
    /// Fixture root,
    /// removed when the test ends.
    root: PathBuf,
    /// The repository whose branch is pushed.
    repo: PathBuf,
    /// The commit of `feature` that is not yet published.
    landed: String,
}

/// The bare remote `name` of the fixture.
fn remote_of(
    rig: &ThreeRemotes,
    name: &str,
) -> PathBuf {
    return rig.root.join(format!("{name}.git"));
}

/// Build the repository `three_remotes` describes.
fn three_remotes(name: &str) -> ThreeRemotes {
    let root = fixture(name);
    let repo = root.join("repo");
    git(&root, &["init", "--quiet", "--initial-branch=main", "repo"]);
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=seed"],
    );
    for remote in REMOTE_NAMES {
        let bare: String = format!("{remote}.git");
        git(
            &root,
            &[
                "init",
                "--bare",
                "--quiet",
                "--initial-branch=main",
                bare.as_str(),
            ],
        );
        let path: PathBuf = root.join(bare.as_str());
        git(
            &repo,
            &[
                "remote",
                "add",
                remote,
                path.to_str().expect("the fixture path is UTF-8"),
            ],
        );
        git(&repo, &["push", "--quiet", remote, "main:main"]);
    }
    git(&repo, &["fetch", "--quiet", "origin"]);
    git(
        &repo,
        &["switch", "--quiet", "--create", BRANCH, "--no-track"],
    );
    git(
        &repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=feature work",
        ],
    );
    let landed: String = String::from_utf8_lossy(&git(&repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
    return ThreeRemotes {
        root,
        repo,
        landed,
    };
}

/// Give `feature` the upstream `remote` and `merge` name,
/// as a person's own `git branch --set-upstream-to` or `git config` writes it.
fn give_the_branch_an_upstream(
    rig: &ThreeRemotes,
    remote: &str,
    merge: &str,
) {
    git(
        &rig.repo,
        &["config", &format!("branch.{BRANCH}.remote"), remote],
    );
    git(
        &rig.repo,
        &["config", &format!("branch.{BRANCH}.merge"), merge],
    );
}

/// One `branch.<name>` setting of the fixture,
/// as the fixture wrote it.
fn setting_of(
    rig: &ThreeRemotes,
    key: &str,
) -> String {
    return setting_in(rig.repo.as_path(), key);
}

/// One setting of the repository at `repo`,
/// as Git writes it.
fn setting_in(
    repo: &Path,
    key: &str,
) -> String {
    return String::from_utf8_lossy(&git(repo, &["config", "--get", key]).stdout)
        .trim()
        .to_owned();
}

/// What real Git's own bare `git push` of the checked-out branch would send,
/// read from `git push --dry-run --porcelain` and never from this crate's code.
#[derive(Debug)]
struct BarePushPlan {
    /// Whether Git refused before updating anything,
    /// which it does for a branch it will not send without a refspec.
    refused: bool,
    /// The remote Git chose,
    /// named by the bare repository beside the fixture (`origin`,
    /// `fork` or `other`),
    /// or the empty text when it refused.
    remote: String,
    /// The remote refs it would update.
    destinations: BTreeSet<String>,
}

/// Ask real Git where its own `git push` of `feature` would send the commit,
/// without sending it.
fn bare_push_plan(repo: &Path) -> BarePushPlan {
    let output = git_output(repo, &["push", "--dry-run", "--porcelain"]);
    let text: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut remote: String = String::new();
    let mut destinations: BTreeSet<String> = BTreeSet::new();
    for line in text.lines() {
        // `To <url>` is the line Git names the remote it chose on,
        // and the fixture's remotes are bare repositories named `<remote>.git`.
        if let Some(url) = line.strip_prefix("To ") {
            let entry: &str = url.rsplit('/').next().unwrap_or(url);
            remote = entry.strip_suffix(".git").unwrap_or(entry).to_owned();
        }
        // A refspec line is `<flag>\t<from>:<to>\t<summary>`,
        // which is the form Git 2.56.1 prints for every cell below.
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 3 {
            continue;
        }
        let Some((source, destination)) = fields[1].split_once(':') else {
            continue;
        };
        if source == BRANCH_REF || source == "HEAD" {
            destinations.insert(destination.to_owned());
        }
    }
    return BarePushPlan {
        refused: !output.status.success(),
        remote,
        destinations,
    };
}

/// The commit every remote holds in `refs/heads/feature` of the fixture,
/// or nothing when it holds no such branch.
fn feature_on(
    rig: &ThreeRemotes,
    remote: &str,
) -> Option<String> {
    return remote_refs(remote_of(rig, remote).as_path())
        .get(BRANCH_REF)
        .cloned();
}

/// One upstream a case gives `feature`,
/// and the settings it writes beside it.
struct UpstreamCase {
    /// Test-name part.
    name: &'static str,
    /// `branch.feature.remote` and `branch.feature.merge`,
    /// which name an upstream no remote-tracking ref stands for.
    upstream: (&'static str, &'static str),
    /// Each `(key, value)` written into the configuration.
    settings: &'static [(&'static str, &'static str)],
}

/// A branch with no upstream goes where the person's own settings send it:
/// `remote.pushDefault` and `branch.<name>.pushRemote` name the remote Git uses,
/// so the service sends the branch there and leaves every other remote alone.
/// The upstream it sets is the one place the service differs from Git,
/// which `push.autoSetupRemote` would have to be set for Git to do
/// (`SPEC.md`,
/// the destination's passage).
#[test]
fn a_branch_with_no_upstream_goes_where_a_plain_push_goes() {
    let cells: [(&str, &[(&str, &str)], &str); 3] = [
        (
            "aps-no-upstream-push-default-fork",
            &[("remote.pushDefault", "fork")],
            "fork",
        ),
        (
            "aps-no-upstream-push-remote-fork",
            &[("branch.feature.pushRemote", "fork")],
            "fork",
        ),
        (
            "aps-no-upstream-current",
            &[("push.default", "current")],
            "origin",
        ),
    ];
    for (name, settings, expected_remote) in cells {
        let rig = three_remotes(name);
        for (key, value) in settings {
            git(&rig.repo, &["config", key, value]);
        }
        let plan = bare_push_plan(rig.repo.as_path());
        assert!(!plan.refused, "{name}: Git sends this branch");
        assert_eq!(
            plan.remote, expected_remote,
            "{name}: Git's own push goes to the remote the settings name"
        );
        assert_eq!(
            plan.destinations,
            BTreeSet::from([BRANCH_REF.to_owned()]),
            "{name}: Git sends the branch to its own name"
        );
        let before: BTreeMap<String, BTreeMap<String, String>> = REMOTE_NAMES
            .iter()
            .map(|remote| {
                return (
                    (*remote).to_owned(),
                    remote_refs(remote_of(&rig, remote).as_path()),
                );
            })
            .collect();
        let (result, err) = service_push_in(rig.repo.as_path(), rig.landed.as_str());
        assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{name}: {err}");
        for remote in REMOTE_NAMES {
            let changed: BTreeMap<String, String> = changed_refs(
                before.get(*remote).expect("a remote of the fixture"),
                &remote_refs(remote_of(&rig, remote).as_path()),
            );
            let expected: BTreeMap<String, String> = match *remote == expected_remote {
                true => BTreeMap::from([(BRANCH_REF.to_owned(), rig.landed.clone())]),
                false => BTreeMap::new(),
            };
            assert_eq!(changed, expected, "{name}: {remote} changed by {changed:?}");
        }
        assert_eq!(
            setting_of(&rig, &format!("branch.{BRANCH}.remote")),
            expected_remote,
            "{name}: the branch now tracks the remote it was sent to"
        );
        assert_eq!(
            setting_of(&rig, &format!("branch.{BRANCH}.merge")),
            BRANCH_REF,
            "{name}: the branch now tracks its own name there"
        );
        remove(&rig.root);
    }
}

/// A branch whose configured upstream has no remote-tracking ref is still a branch with that upstream:
/// Git reads `branch.<name>.remote` and `branch.<name>.merge`,
/// so the service sends the branch where the settings send it
/// and never rewrites the settings to `origin` and the branch's own name.
///
/// Git 2.56.1 answers,
/// taken from `git push --dry-run --porcelain` in each cell:
/// a tracked branch of the same name is created on the tracked remote,
/// one of another name under `simple` is refused (`fatal: The upstream branch of your current branch does not match`),
/// the same branch in a triangle goes to its own name on the push remote,
/// `push.default=upstream` recreates the tracked branch,
/// and a `merge` value that is not a full ref name is refused.
/// Every cell now agrees with Git:
/// a differently named upstream on another remote that was not chosen as push remote is skipped
/// as Git refuses it,
/// while a chosen push remote still sends the branch under its own name.
#[test]
fn a_branch_whose_upstream_is_gone_is_not_pushed_where_the_person_did_not_name() {
    let cells: [UpstreamCase; 5] = [
        UpstreamCase {
            name: "aps-gone-upstream-same-name",
            upstream: ("origin", "refs/heads/feature"),
            settings: &[],
        },
        UpstreamCase {
            name: "aps-gone-upstream-other-name",
            upstream: ("other", "refs/heads/gone-branch"),
            settings: &[],
        },
        UpstreamCase {
            name: "aps-gone-upstream-other-name-push-default-fork",
            upstream: ("origin", "refs/heads/gone-branch"),
            settings: &[("remote.pushDefault", "fork")],
        },
        UpstreamCase {
            name: "aps-gone-upstream-other-name-upstream-mode",
            upstream: ("other", "refs/heads/gone-branch"),
            settings: &[("push.default", "upstream")],
        },
        UpstreamCase {
            name: "aps-gone-upstream-short-merge-name",
            upstream: ("origin", "main"),
            settings: &[],
        },
    ];
    for cell in cells {
        let name: &str = cell.name;
        let rig = three_remotes(name);
        give_the_branch_an_upstream(&rig, cell.upstream.0, cell.upstream.1);
        for (key, value) in cell.settings {
            git(&rig.repo, &["config", key, value]);
        }
        let plan = bare_push_plan(rig.repo.as_path());
        let before: BTreeMap<String, BTreeMap<String, String>> = REMOTE_NAMES
            .iter()
            .map(|remote| {
                return (
                    (*remote).to_owned(),
                    remote_refs(remote_of(&rig, remote).as_path()),
                );
            })
            .collect();
        let (result, err) = service_push_in(rig.repo.as_path(), rig.landed.as_str());
        assert_eq!(
            setting_of(&rig, &format!("branch.{BRANCH}.remote")),
            cell.upstream.0,
            "{name}: the remote the person set is left as it was ({err})"
        );
        assert_eq!(
            setting_of(&rig, &format!("branch.{BRANCH}.merge")),
            cell.upstream.1,
            "{name}: the branch the person set is left as it was ({err})"
        );
        for remote in REMOTE_NAMES {
            let changed: BTreeMap<String, String> = changed_refs(
                before.get(*remote).expect("a remote of the fixture"),
                &remote_refs(remote_of(&rig, remote).as_path()),
            );
            let expected: BTreeMap<String, String> = match (plan.refused, *remote == plan.remote) {
                (true, _) | (false, false) => BTreeMap::new(),
                (false, true) => plan
                    .destinations
                    .iter()
                    .map(|destination| {
                        return (destination.clone(), rig.landed.clone());
                    })
                    .collect(),
            };
            assert_eq!(
                changed, expected,
                "{name}: {remote} changed by {changed:?}; Git's own plan was {plan:?}"
            );
        }
        match plan.refused {
            true => {
                assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{name}: {err}");
                assert_ne!(result.shown, "", "{name}: a skip says why: {err}");
            }
            false => assert_eq!(
                result.outcome,
                AutoPushOutcome::Pushed,
                "{name}: Git sends it, so the service does too: {err}"
            ),
        }
        remove(&rig.root);
    }
}

/// The recorded fallback:
/// a branch with no upstream in a repository that names no remote still goes to `origin` under its own
/// name and takes it as its upstream,
/// where Git itself refuses ("The current branch feature has no upstream branch") unless
/// `push.autoSetupRemote` is set.
/// This is the one place the destination is not Git's own,
/// and it is the owner's answer of 2026-11-16 (`SPEC.md`,
/// the destination's passage).
#[test]
fn a_branch_with_no_upstream_and_no_remote_named_goes_to_origin_as_the_record_says() {
    let rig = three_remotes("aps-no-upstream-nothing-set");
    let plan = bare_push_plan(rig.repo.as_path());
    assert!(plan.refused, "Git refuses this branch without a fallback");
    let (result, err) = service_push_in(rig.repo.as_path(), rig.landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(
        feature_on(&rig, "origin"),
        Some(rig.landed.clone()),
        "the recorded fallback sends the branch to origin"
    );
    assert_eq!(
        feature_on(&rig, "fork"),
        None,
        "no other remote received it"
    );
    assert_eq!(
        setting_of(&rig, &format!("branch.{BRANCH}.remote")),
        "origin"
    );
    assert_eq!(
        setting_of(&rig, &format!("branch.{BRANCH}.merge")),
        BRANCH_REF
    );
    remove(&rig.root);
}

/// The branch the fork and one-remote controls publish,
/// whose upstream is `refs/heads/main` on another remote.
const FOLLOWED_BRANCH: &str = "my-fix";

/// The full ref name of `FOLLOWED_BRANCH`.
const FOLLOWED_BRANCH_REF: &str = "refs/heads/my-fix";

/// A repository whose `FOLLOWED_BRANCH` follows a differently named branch on `upstream`,
/// with an unpublished commit on it.
struct ForkWithUpstream {
    /// Fixture root,
    /// removed when the control ends.
    root: PathBuf,
    /// The repository whose branch is published.
    repo: PathBuf,
    /// The bare remote `origin`,
    /// the person's fork.
    origin: PathBuf,
    /// The bare remote `upstream`,
    /// the shared repository.
    upstream: PathBuf,
    /// The commit of `FOLLOWED_BRANCH` that is not yet published.
    landed: String,
}

/// A bare remote holding `main`,
/// with one seed commit,
/// so a branch can follow its `main`.
fn bare_remote_with_main(
    root: &Path,
    name: &str,
) -> PathBuf {
    git(
        root,
        &["init", "--bare", "--quiet", "--initial-branch=main", name],
    );
    return root.join(name);
}

/// A repository with `origin` as a fork and `upstream` as the shared remote,
/// `FOLLOWED_BRANCH` following `upstream/main`,
/// and one commit of it that nothing published.
fn fork_with_upstream(name: &str) -> ForkWithUpstream {
    let root: PathBuf = fixture(name);
    let origin: PathBuf = bare_remote_with_main(root.as_path(), "origin.git");
    let upstream: PathBuf = bare_remote_with_main(root.as_path(), "upstream.git");
    git(&root, &["init", "--quiet", "--initial-branch=main", "repo"]);
    let repo: PathBuf = root.join("repo");
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=seed"],
    );
    git(
        &repo,
        &["remote", "add", "origin", origin.to_str().expect("UTF-8")],
    );
    git(
        &repo,
        &[
            "remote",
            "add",
            "upstream",
            upstream.to_str().expect("UTF-8"),
        ],
    );
    git(&repo, &["push", "--quiet", "origin", "main:main"]);
    git(&repo, &["push", "--quiet", "upstream", "main:main"]);
    git(&repo, &["fetch", "--quiet", "upstream"]);
    git(
        &repo,
        &[
            "switch",
            "--quiet",
            "--create",
            FOLLOWED_BRANCH,
            "--track",
            "upstream/main",
        ],
    );
    git(
        &repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=my-fix work",
        ],
    );
    let landed: String = head_of(repo.as_path());
    return ForkWithUpstream {
        root,
        repo,
        origin,
        upstream,
        landed,
    };
}

/// A repository whose only remote is `upstream`,
/// `FOLLOWED_BRANCH` following `upstream/main`,
/// and one commit of it that nothing published.
fn one_upstream_remote(name: &str) -> ForkWithUpstream {
    let root: PathBuf = fixture(name);
    let upstream: PathBuf = bare_remote_with_main(root.as_path(), "upstream.git");
    git(&root, &["init", "--quiet", "--initial-branch=main", "repo"]);
    let repo: PathBuf = root.join("repo");
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=seed"],
    );
    git(
        &repo,
        &[
            "remote",
            "add",
            "upstream",
            upstream.to_str().expect("UTF-8"),
        ],
    );
    git(&repo, &["push", "--quiet", "upstream", "main:main"]);
    git(&repo, &["fetch", "--quiet", "upstream"]);
    git(
        &repo,
        &[
            "switch",
            "--quiet",
            "--create",
            FOLLOWED_BRANCH,
            "--track",
            "upstream/main",
        ],
    );
    git(
        &repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=my-fix work",
        ],
    );
    let landed: String = head_of(repo.as_path());
    let no_origin: PathBuf = root.join("no-origin");
    return ForkWithUpstream {
        root,
        repo,
        origin: no_origin,
        upstream,
        landed,
    };
}

/// The fork-and-upstream control:
/// a branch following another name on an unchosen push remote stays off every remote,
/// and the note names `upstream`,
/// says the commit was not sent,
/// gives the command that sends it to `origin`,
/// and names the setting that makes that choice permanent.
#[test]
fn auto_push_skips_a_branch_following_another_name_on_an_unchosen_remote() {
    let rig: ForkWithUpstream = fork_with_upstream("auto-push-followed-elsewhere");
    let origin_before: BTreeMap<String, String> = remote_refs(rig.origin.as_path());
    let upstream_before: BTreeMap<String, String> = remote_refs(rig.upstream.as_path());
    let (result, err) =
        service_push_of_branch_in(rig.repo.as_path(), FOLLOWED_BRANCH_REF, rig.landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(rig.origin.as_path()),
        origin_before,
        "origin received nothing"
    );
    assert_eq!(
        remote_refs(rig.upstream.as_path()),
        upstream_before,
        "upstream received nothing"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.remote")
        ),
        "upstream",
        "the branch keeps the remote it follows"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.merge")
        ),
        "refs/heads/main",
        "the branch keeps the branch it follows"
    );
    for needle in [
        "upstream",
        "commit was not sent",
        "git push -- origin my-fix",
        "branch.my-fix.pushRemote",
        "push.default",
    ] {
        assert!(
            result.shown.contains(needle),
            "the note names {needle}: {}",
            result.shown
        );
    }
    remove(&rig.root);
}

/// The same fork case with `remote.pushDefault=origin`:
/// the push remote was chosen by the person,
/// so the branch goes to its own name on `origin` and nowhere else.
#[test]
fn auto_push_sends_a_following_branch_to_origin_when_remote_push_default_names_origin() {
    let rig: ForkWithUpstream = fork_with_upstream("auto-push-followed-push-default-origin");
    git(&rig.repo, &["config", "remote.pushDefault", "origin"]);
    let upstream_before: BTreeMap<String, String> = remote_refs(rig.upstream.as_path());
    let (result, err) =
        service_push_of_branch_in(rig.repo.as_path(), FOLLOWED_BRANCH_REF, rig.landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(rig.origin.as_path())
            .get(FOLLOWED_BRANCH_REF)
            .cloned(),
        Some(rig.landed.clone()),
        "the branch reached origin under its own name"
    );
    assert_eq!(
        remote_refs(rig.upstream.as_path()),
        upstream_before,
        "upstream received nothing"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.remote")
        ),
        "upstream",
        "the branch keeps the remote it follows"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.merge")
        ),
        "refs/heads/main",
        "the branch keeps the branch it follows"
    );
    assert!(
        !result.shown.contains("was not pushed"),
        "no notice of a push that was not made: {}",
        result.shown
    );
    remove(&rig.root);
}

/// The same fork case with `branch.my-fix.pushRemote=upstream`:
/// the push remote was chosen by the person,
/// so the branch goes to its own name on `upstream` and nowhere else.
#[test]
fn auto_push_sends_a_following_branch_to_its_chosen_push_remote() {
    let rig: ForkWithUpstream = fork_with_upstream("auto-push-followed-push-remote-upstream");
    git(
        &rig.repo,
        &[
            "config",
            &format!("branch.{FOLLOWED_BRANCH}.pushRemote"),
            "upstream",
        ],
    );
    let origin_before: BTreeMap<String, String> = remote_refs(rig.origin.as_path());
    let (result, err) =
        service_push_of_branch_in(rig.repo.as_path(), FOLLOWED_BRANCH_REF, rig.landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Pushed, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(rig.upstream.as_path())
            .get(FOLLOWED_BRANCH_REF)
            .cloned(),
        Some(rig.landed.clone()),
        "the branch reached upstream under its own name"
    );
    assert_eq!(
        remote_refs(rig.origin.as_path()),
        origin_before,
        "origin received nothing"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.remote")
        ),
        "upstream",
        "the branch keeps the remote it follows"
    );
    assert_eq!(
        setting_in(
            rig.repo.as_path(),
            &format!("branch.{FOLLOWED_BRANCH}.merge")
        ),
        "refs/heads/main",
        "the branch keeps the branch it follows"
    );
    assert!(
        !result.shown.contains("was not pushed"),
        "no notice of a push that was not made: {}",
        result.shown
    );
    remove(&rig.root);
}

/// A repository whose only remote is named `upstream`:
/// with no `origin` to fall back to and no chosen push remote,
/// the branch following `upstream/main` is skipped,
/// the note names `upstream` and omits the command to `origin`.
#[test]
fn auto_push_skips_a_following_branch_on_the_only_remote_when_it_is_not_origin() {
    let rig: ForkWithUpstream = one_upstream_remote("auto-push-followed-only-upstream");
    let upstream_before: BTreeMap<String, String> = remote_refs(rig.upstream.as_path());
    let (result, err) =
        service_push_of_branch_in(rig.repo.as_path(), FOLLOWED_BRANCH_REF, rig.landed.as_str());
    assert_eq!(result.outcome, AutoPushOutcome::Skipped, "{err}");
    assert_eq!(result.exit_code, 0, "{err}");
    assert_eq!(
        remote_refs(rig.upstream.as_path()),
        upstream_before,
        "upstream received nothing"
    );
    for needle in [
        "upstream",
        "commit was not sent",
        "branch.my-fix.pushRemote",
        "push.default",
    ] {
        assert!(
            result.shown.contains(needle),
            "the note names {needle}: {}",
            result.shown
        );
    }
    assert!(
        !result.shown.contains("git push -- origin"),
        "the note gives no command to an `origin` that is not there: {}",
        result.shown
    );
    remove(&rig.root);
}

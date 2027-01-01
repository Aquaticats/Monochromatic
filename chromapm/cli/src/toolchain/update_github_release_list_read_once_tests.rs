//! Unit tests of one `update` over several `tagPrefix` declarations of the same repository:
//! the release list is read once per page for the whole run,
//! each declaration still takes the highest version of its own prefix,
//! and a later update reads the list again rather than reusing an earlier answer.
//! Why:
//! A real `chromapm update` of four declarations against one private endpoint sent four requests for
//! `releases?per_page=100&page=1`,
//! and the selected prefixes of one repository cost the same page once.
//! These controls assert the URLs and the count the fake network recorded,
//! so one request per declaration fails here,
//! and they assert the version and archive each entry locks.
//! The releases are stand-ins the fake network serves and stand for no real repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = { tools: { alpha: { request: 'github:o/r@latest', tagPrefix: 'alpha-v' }, beta: { request: 'github:o/r@latest', tagPrefix: 'beta-v' } } };
//! const report = runUpdate(scope, env, new FakeRunner(), http, linux(), false);
//! expect(http.requests).toEqual([pageUrl(1)]);
//! ```

use std::fs;

use super::fakes::{
    FakeHttp,
    FakeRunner,
};
use super::fixtures::sample_scope_on_disk;
use super::scope::{
    EnvMap,
    Scope,
};
use super::update::{
    OutcomeKind,
    run_update,
};
use super::update_github_prefix_tests::{
    full_page_of_other_releases,
    listed,
    page_url,
};
use super::update_tests::{
    linux,
    outcome_of,
    read_lock,
};

/// What:
/// A plan whose two entries ask for two programs of one repository,
/// each by the start of its tag.
/// Why:
/// The two entries name one repository,
/// so one release list answers both,
/// and their highest versions differ,
/// so each entry can be seen taking its own.
const PLAN_WITH_TWO_PREFIXES: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "alpha": { "request": "github:o/r@latest", "route": "archive", "bins": ["alpha"], "options": { "tagPrefix": "alpha-v" } },
    "beta": { "request": "github:o/r@latest", "route": "archive", "bins": ["beta"], "options": { "tagPrefix": "beta-v" } }
  }
}
"#;

/// What:
/// A scope holding the two-prefix plan and no lock,
/// so the run resolves both entries.
/// Why:
/// The release list a first resolution reads is the one these controls count,
/// and a lock row from an earlier run would keep a pinned entry out of the count.
fn two_prefixes_scope() -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = sample_scope_on_disk();
    fs::write(&scope.plan_file, PLAN_WITH_TWO_PREFIXES).expect("write the plan");
    fs::remove_file(&scope.lock_file).expect("start without a lock");
    return (directory, scope, env);
}

/// What:
/// The URL the lock records for the Linux x64 archive of one tool.
/// Why:
/// A shared list has to leave each entry paired with the release of its own prefix,
/// and a version that reads correctly but a URL from the other program would still install the wrong file.
fn linux_x64_url(
    scope: &Scope,
    id: &str,
) -> String {
    let lock = read_lock(scope);
    let tool = lock.tool(id).expect("the lock holds the tool");
    return tool
        .artifacts
        .iter()
        .find(|(platform, _)| return platform == "linux-x64")
        .expect("a Linux x64 row")
        .1
        .url
        .clone();
}

/// What:
/// Two prefixes of one repository whose highest versions sit on one short page take their own versions,
/// and the run reads that page once.
/// Why:
/// A short page ends the search,
/// so one request answers both entries;
/// a request per declaration records the same URL twice,
/// which is the duplicate a real update sent four times.
#[test]
fn one_short_page_answers_two_prefixes_of_one_repository_in_one_request() {
    let (_directory, scope, env) = two_prefixes_scope();
    let http = FakeHttp::new();
    // The list is ordered by creation, not by version: each program's lower release comes first,
    // and a release of a third program sits between them.
    let list: Vec<String> = vec![
        listed("beta-v2.0.0", false, false),
        listed("other-v9.0.0", false, false),
        listed("alpha-v1.0.0", false, false),
        listed("alpha-v3.1.0", false, false),
        listed("beta-v2.4.0", false, false),
    ];
    http.serve(&page_url(1), format!("[{}]", list.join(", ")).as_bytes());
    let report = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the run resolves both entries");
    assert_eq!(
        *http.gzip_requests.borrow(),
        [page_url(1)],
        "both tool prefixes share a single request for compressed release metadata"
    );
    assert_eq!(
        report
            .outcomes
            .iter()
            .map(|outcome| return outcome.id.as_str())
            .collect::<Vec<&str>>(),
        vec!["alpha", "beta"],
        "one outcome per plan entry, in plan order"
    );
    assert_eq!(
        outcome_of(&report, "alpha"),
        &OutcomeKind::Added {
            version: "3.1.0".to_string()
        },
        "alpha takes the highest version after its own prefix, not the first match"
    );
    assert_eq!(
        outcome_of(&report, "beta"),
        &OutcomeKind::Added {
            version: "2.4.0".to_string()
        },
        "beta takes the highest version after its own prefix"
    );
    assert_eq!(
        linux_x64_url(&scope, "alpha"),
        "https://github.com/o/r/releases/download/alpha-v3.1.0/alpha-v3.1.0-linux-x64.tar.gz",
        "alpha's archive is the one of its own release"
    );
    assert_eq!(
        linux_x64_url(&scope, "beta"),
        "https://github.com/o/r/releases/download/beta-v2.4.0/beta-v2.4.0-linux-x64.tar.gz",
        "beta's archive is the one of its own release"
    );
    assert_eq!(
        http.requests(),
        vec![page_url(1)],
        "the run read the short page once for both entries; a request per declaration records it twice"
    );
}

/// What:
/// Two prefixes of one repository whose releases sit on a full page and the short page after it
/// take their own versions,
/// and the run reads each page once.
/// Why:
/// A full page does not end the search,
/// so both entries walk the same two pages;
/// reading the list per declaration records four requests for two pages.
#[test]
fn a_full_page_and_a_short_one_are_read_once_each_for_two_prefixes() {
    let (_directory, scope, env) = two_prefixes_scope();
    let http = FakeHttp::new();
    http.serve(&page_url(1), full_page_of_other_releases().as_bytes());
    let second: Vec<String> = vec![
        listed("beta-v2.6.0", false, false),
        listed("alpha-v4.0.0", false, false),
        listed("beta-v2.5.0", false, false),
        listed("alpha-v3.9.0", false, false),
    ];
    http.serve(&page_url(2), format!("[{}]", second.join(", ")).as_bytes());
    let report = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the run resolves both entries");
    assert_eq!(
        outcome_of(&report, "alpha"),
        &OutcomeKind::Added {
            version: "4.0.0".to_string()
        }
    );
    assert_eq!(
        outcome_of(&report, "beta"),
        &OutcomeKind::Added {
            version: "2.6.0".to_string()
        }
    );
    assert_eq!(
        linux_x64_url(&scope, "alpha"),
        "https://github.com/o/r/releases/download/alpha-v4.0.0/alpha-v4.0.0-linux-x64.tar.gz"
    );
    assert_eq!(
        linux_x64_url(&scope, "beta"),
        "https://github.com/o/r/releases/download/beta-v2.6.0/beta-v2.6.0-linux-x64.tar.gz"
    );
    assert_eq!(
        http.requests(),
        vec![page_url(1), page_url(2)],
        "the run read page 1 once and page 2 once for both entries; a request per declaration records four"
    );
}

/// What:
/// A second `update` of the same two entries reads the list again,
/// and takes the versions the publisher has answered with since.
/// Why:
/// A list kept beyond the run that read it would answer the next update with a version that is no longer the
/// highest one,
/// which is the stale answer the lock exists to avoid.
#[test]
fn a_later_update_reads_the_list_again_rather_than_reusing_the_earlier_answer() {
    let (_directory, scope, env) = two_prefixes_scope();
    let http = FakeHttp::new();
    let earlier: Vec<String> = vec![
        listed("alpha-v1.0.0", false, false),
        listed("beta-v1.1.0", false, false),
    ];
    let later: Vec<String> = vec![
        listed("alpha-v1.2.0", false, false),
        listed("beta-v1.3.0", false, false),
    ];
    // The first reply is the one the first run reads; every request after it is answered by the later list.
    http.serve_once(&page_url(1), format!("[{}]", earlier.join(", ")).as_bytes());
    http.serve(&page_url(1), format!("[{}]", later.join(", ")).as_bytes());
    let first = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the first run resolves both entries");
    assert_eq!(
        outcome_of(&first, "alpha"),
        &OutcomeKind::Added {
            version: "1.0.0".to_string()
        }
    );
    assert_eq!(
        outcome_of(&first, "beta"),
        &OutcomeKind::Added {
            version: "1.1.0".to_string()
        }
    );
    assert_eq!(
        http.requests(),
        vec![page_url(1)],
        "the first run read the short page once for both entries"
    );
    let second = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the second run resolves both entries");
    assert_eq!(
        second
            .outcomes
            .iter()
            .map(|outcome| return outcome.id.as_str())
            .collect::<Vec<&str>>(),
        vec!["alpha", "beta"],
        "one outcome per plan entry, in plan order"
    );
    assert_eq!(
        outcome_of(&second, "alpha"),
        &OutcomeKind::Updated {
            old_version: "1.0.0".to_string(),
            new_version: "1.2.0".to_string()
        },
        "the second run answers with the list the publisher serves now"
    );
    assert_eq!(
        outcome_of(&second, "beta"),
        &OutcomeKind::Updated {
            old_version: "1.1.0".to_string(),
            new_version: "1.3.0".to_string()
        }
    );
    assert_eq!(
        http.requests(),
        vec![page_url(1), page_url(1)],
        "each update read the short page once for both entries; a list kept from the first run leaves the second with no request"
    );
}

/// What:
/// An update whose one read of the list failed is followed by an update that reads the list again and resolves both
/// entries from it.
/// Why:
/// A failure kept past the run that met it would turn a publisher's bad moment into an answer the next update never
/// asks about;
/// the control counts the reads of the second run alone,
/// so it says nothing about how many reads a run makes when its own read fails.
#[test]
fn a_failed_read_of_the_list_is_not_reused_by_the_next_update() {
    let (_directory, scope, env) = two_prefixes_scope();
    let http = FakeHttp::new();
    let list: Vec<String> = vec![
        listed("alpha-v1.0.0", false, false),
        listed("beta-v1.1.0", false, false),
    ];
    // The first request of the first run fails; every request after it is answered by the list.
    http.fail_first(&page_url(1), "timed out", 1);
    http.serve(&page_url(1), format!("[{}]", list.join(", ")).as_bytes());
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("a run whose lookups failed answers with a report");
    let reads_after_the_failure = http.requests().len();
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the second run resolves both entries");
    let lock = read_lock(&scope);
    assert_eq!(
        lock.tool("alpha").expect("alpha is locked").version,
        "1.0.0",
        "the second run answers from the list it read, not from the earlier failure"
    );
    assert_eq!(lock.tool("beta").expect("beta is locked").version, "1.1.0");
    assert_eq!(
        http.requests().len(),
        reads_after_the_failure + 1,
        "the second run read the short page once for both entries; a failure kept from the first attempt answers it without a request"
    );
}

/// A failed named update cannot publish a lock.
/// A later command gets another chance at the same repository.
#[test]
fn an_update_that_must_stop_reuses_the_failure_but_never_a_partial_list() {
    use super::update::run_update_for;

    let (_directory, scope, env) = two_prefixes_scope();
    let old = FakeHttp::new();
    old.serve(
        &page_url(1),
        format!(
            "[{},{}]",
            listed("alpha-v1.0.0", false, false),
            listed("beta-v1.0.0", false, false)
        )
        .as_bytes(),
    );
    let runner = FakeRunner::new();
    let host = linux();
    let original = run_update(&scope, &env, &runner, &old, &host, false).expect("seed the lock");
    assert!(original.wrote);
    let saved = fs::read(&scope.lock_file).expect("original lock");
    let http = FakeHttp::new();
    http.serve(&page_url(1), full_page_of_other_releases().as_bytes());
    http.fail_first(&page_url(2), "the transfer broke", 1);
    http.serve(
        &page_url(2),
        format!(
            "[{},{}]",
            listed("alpha-v2.0.0", false, false),
            listed("beta-v3.0.0", false, false)
        )
        .as_bytes(),
    );
    let names = [String::from("alpha"), String::from("beta")];
    let failed = run_update_for(&scope, &env, &runner, &http, &host, false, &names)
        .expect("failed lookups appear in the report");
    assert!(!failed.wrote);
    assert_eq!(fs::read(&scope.lock_file).expect("unchanged lock"), saved);
    assert_eq!(http.requests(), [page_url(1), page_url(2)]);
    for name in &names {
        assert!(
            matches!(outcome_of(&failed, name), OutcomeKind::Failed { reason } if reason.contains("the transfer broke") && reason.contains(&page_url(2))),
            "{name} should report the page that failed"
        );
    }
    let next = run_update_for(&scope, &env, &runner, &http, &host, false, &names)
        .expect("try the same names again");
    assert!(next.wrote);
    let current = read_lock(&scope);
    assert_eq!(current.tool("alpha").expect("first tool").version, "2.0.0");
    assert_eq!(current.tool("beta").expect("second tool").version, "3.0.0");
    assert_eq!(
        http.requests(),
        [page_url(1), page_url(2), page_url(1), page_url(2)]
    );
}

/// A plain sweep can hold one tool and update another.
/// A check can still report which of the remaining tools would move.
#[test]
fn a_partial_update_and_a_check_can_still_recover_for_the_next_tool() {
    for check in [false, true] {
        let (_directory, scope, env) = two_prefixes_scope();
        let http = FakeHttp::new();
        http.fail_first(&page_url(1), "the first attempt failed", 1);
        http.serve(
            &page_url(1),
            format!("[{}]", listed("beta-v1.1.0", false, false)).as_bytes(),
        );
        let report = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), check)
            .expect("one failure still leaves a useful second answer");
        assert_eq!(http.requests(), [page_url(1), page_url(1)]);
        assert_eq!(report.wrote, !check);
        assert_eq!(report.has_failures(), check);
        assert_eq!(report.has_holds(), !check);
        assert!(
            matches!(outcome_of(&report,"beta"),OutcomeKind::Added { version } if version == "1.1.0")
        );
    }
}

/// Only a failed list walk can stop every program in the same repository.
/// A complete list supplies an independent answer for each prefix.
#[test]
fn a_missing_prefix_does_not_hide_another_tools_release() {
    use super::update::run_update_for;

    let (_directory, scope, env) = two_prefixes_scope();
    let http = FakeHttp::new();
    http.serve(
        &page_url(1),
        format!("[{}]", listed("beta-v1.1.0", false, false)).as_bytes(),
    );
    let report = run_update_for(
        &scope,
        &env,
        &FakeRunner::new(),
        &http,
        &linux(),
        false,
        &[String::from("alpha"), String::from("beta")],
    )
    .expect("a report on both prefixes");
    assert!(matches!(
        outcome_of(&report, "alpha"),
        OutcomeKind::Failed { .. }
    ));
    assert_eq!(
        outcome_of(&report, "beta"),
        &OutcomeKind::Added {
            version: "1.1.0".to_string()
        }
    );
    assert_eq!(http.requests(), [page_url(1)]);
    assert!(!report.wrote);
    assert!(!scope.lock_file.exists());
}

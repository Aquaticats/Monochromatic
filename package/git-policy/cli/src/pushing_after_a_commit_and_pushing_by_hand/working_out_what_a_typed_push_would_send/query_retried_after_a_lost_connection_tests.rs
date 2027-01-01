//! What:
//!  Controls that the wrapper's own remote query is tried again after a reset connection and serves on the next try,
//!  and that a server's 404 answer is returned without another try.
//! Why:
//!  A person's push runs the manual-push probe's dry-run push and ls-remote confirmation before the push itself;
//!  2026-12-18 refused connections failed that probe before the person's command could run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const server = SmartHttp.startAfterResets(projects, 1);
//! const output = runQueryRetryingLostConnection(git, ['ls-remote', url]);
//! expect(output.code).toBe(0); expect(server.connections()).toBeGreaterThan(1);
//! ```
#![cfg(unix)]

use super::run_query_retrying_a_lost_connection;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::smart_http_support::SmartHttp;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  A push-capable Git context in a fixture seed repository,
///  the bare remote its push set up,
///  and a smart-HTTP server.
/// Why:
///  The query needs a real repository and a loopback remote that can reset its first connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stage(name: string, resets: number): { root, seed, server }
/// ```
fn stage(
    name: &str,
    resets: u32,
) -> (PathBuf, PathBuf, SmartHttp) {
    let root: PathBuf = fixture(name);
    let projects: PathBuf = root.join("projects");
    std::fs::create_dir(projects.as_path()).expect("projects folder");
    let remote: PathBuf = projects.join("served.git");
    git(
        root.as_path(),
        &[
            "init",
            "--bare",
            "--quiet",
            "--initial-branch=main",
            remote.to_str().expect("a text path"),
        ],
    );
    let seed: PathBuf = repository(root.as_path(), "seed");
    git(
        seed.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a text path"),
        ],
    );
    git(
        seed.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let server: SmartHttp = SmartHttp::start_after_resets(projects.as_path(), resets);
    return (root, seed, server);
}

/// What:
///  A Git context whose real Git and environment match the fixture's own.
/// Why:
///  The query must run the fixture's Git with no account setting and a disposable cache place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const git = { real_git: REAL_GIT, cwd: seed, environment: isolatedOverlay(), lfs: false };
/// ```
fn push_git(seed: &std::path::Path) -> PushGit {
    let state: PathBuf = seed.join(".state");
    std::fs::create_dir_all(state.as_path()).expect("the fixture's state folder");
    let mut environment: Vec<(OsString, OsString)> = isolated_overlay();
    environment.push((OsString::from("XDG_STATE_HOME"), state.into_os_string()));
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from(REAL_GIT),
        cwd: seed.to_path_buf(),
        environment,
        lfs: false,
    };
}

/// What:
///  An ls-remote query whose first connection is reset succeeds on its second try.
/// Why:
///  The manual-push probe's confirmation query meets the same refusal and must repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(query(['ls-remote', url]).code).toBe(0);
/// ```
#[test]
fn a_query_is_tried_again_after_a_reset_connection() {
    let (root, seed, server) = stage("query-reset-ls-remote", 1);
    let url: String = format!("http://127.0.0.1:{}/served.git", server.port());
    let arguments: Vec<OsString> = vec![OsString::from("ls-remote"), OsString::from(url)];
    let output =
        run_query_retrying_a_lost_connection(&push_git(seed.as_path()), arguments.as_slice())
            .expect("the query runs");
    assert_eq!(output.code, Some(0), "the second try succeeded");
    assert!(
        server.connections() >= 2,
        "the server saw the reset and the try after it: {}",
        server.connections()
    );
    drop(server);
    remove(root.as_path());
}

/// What:
///  A missing repository's 404 answer is returned without another try.
/// Why:
///  The query retry must never repeat a failure the server answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(query(['ls-remote', missingUrl]).code).not.toBe(0);
/// expect(server.connections()).toBe(1);
/// ```
#[test]
fn a_server_answer_is_not_tried_again() {
    let (root, seed, server) = stage("query-no-retry-on-404", 0);
    let url: String = format!("http://127.0.0.1:{}/missing.git", server.port());
    let arguments: Vec<OsString> = vec![OsString::from("ls-remote"), OsString::from(url)];
    let output =
        run_query_retrying_a_lost_connection(&push_git(seed.as_path()), arguments.as_slice())
            .expect("the query runs");
    assert_ne!(output.code, Some(0), "the missing repository failed");
    assert_eq!(
        server.connections(),
        1,
        "the server's 404 was not tried again"
    );
    drop(server);
    remove(root.as_path());
}

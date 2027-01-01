//! What:
//!  Controls that the relay tries an HTTP(S) command again when the stand-in remote resets its first connection,
//!  then serves the real `git http-backend` on the same loopback port,
//!  and that a server's 404 answer is not tried again.
//! Why:
//!  2026-12-18 refused connections to `github.com` broke pushes for minutes,
//!  and Git retries only HTTP 429.
//!  A local stand-in that resets one connection and then serves makes the failure common
//!  and proves the wrapper's own retry end to end with real Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const server = SmartHttp.startAfterResets(projects, 1);
//! const run = relayWhenATransportCarries(REAL_GIT, ['-C', seed, 'ls-remote', url], overlay, 'person');
//! expect(run.exitCode()).toBe(0); expect(server.connections()).toBeGreaterThan(1);
//! ```
#![cfg(unix)]

use crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::{
    relay_when_a_transport_carries,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::smart_http_support::SmartHttp;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  A fixture root whose `projects/served.git` bare repository holds one commit,
///  the seed repository that made it,
///  and a server in front of `projects`.
/// Why:
///  The relayed command needs a real repository to read over HTTP,
///  and the server can reset its first connections before serving that repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stage(name: string, resets: number): { root, seed, server }
/// ```
fn stage(
    name: &str,
    resets: u32,
) -> (PathBuf, PathBuf, SmartHttp) {
    // What: `root` is this control's own disposable fixture folder.
    // Why:  Every control owns its repository, server and cleanup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture(name);
    // ```
    let root: PathBuf = fixture(name);
    // What: `projects` is the folder `git http-backend` serves repositories under.
    // Why:  The URL's path names `served.git` below this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const projects = join(root, 'projects'); mkdir(projects);
    // ```
    let projects: PathBuf = root.join("projects");
    std::fs::create_dir(projects.as_path()).expect("projects folder");
    // What: `remote` is the bare repository the server exposes.
    // Why:  A bare repository holds the commit `ls-remote` and `fetch` read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remote = join(projects, 'served.git');
    // ```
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
    // What: `seed` is a repository with one commit on `main`.
    // Why:  The commit is pushed into the bare remote so the served repository has a ref.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seed = repository(root, 'seed');
    // ```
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
    // What: `server` serves `projects` on a loopback port after resetting `resets` connections.
    // Why:  The relay must meet the reset, retry, and then reach the real backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = SmartHttp.startAfterResets(projects, resets);
    // ```
    let server: SmartHttp = SmartHttp::start_after_resets(projects.as_path(), resets);
    // What: `(root, seed, server)` is the tuple this fixture hands back.
    // Why:  The control cleans the root after dropping the server, and runs Git in the seed repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [root, seed, server];
    // ```
    return (root, seed, server);
}

/// What:
///  The words of one relayed command line for `repository` and `url`.
/// Why:
///  The relay reads Git's global options and the command's own words exactly as the person typed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (repo, command, url) => ['-C', repo, command, url];
/// ```
fn command_words(
    repository: &std::path::Path,
    command: &str,
    url: &str,
) -> Vec<OsString> {
    return vec![
        OsString::from("-C"),
        repository.as_os_str().to_os_string(),
        OsString::from(command),
        OsString::from(url),
    ];
}

/// What:
///  An ls-remote whose first connection is reset succeeds on its second try.
/// Why:
///  This is the failure 2026-12-18 met,
///  made common by a stand-in that resets once and then serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(relay('ls-remote', url).exitCode()).toBe(0);
/// ```
#[test]
fn ls_remote_is_tried_again_after_a_reset_connection() {
    let (root, seed, server) = stage("relay-reset-ls-remote", 1);
    // What: `url` is the loopback smart-HTTP address of the bare repository.
    // Why:  The relay reads this URL and retries its connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const url = `http://127.0.0.1:${server.port()}/served.git`;
    // ```
    let url: String = format!("http://127.0.0.1:{}/served.git", server.port());
    let arguments: Vec<OsString> = command_words(seed.as_path(), "ls-remote", url.as_str());
    let result = relay_when_a_transport_carries(
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        StartOwner::Person,
    )
    .expect("an HTTP ls-remote is relayed")
    .expect("real Git starts");
    assert_eq!(
        result.exit_code(),
        0,
        "the second try served the repository: {:?}",
        result
    );
    assert!(
        server.connections() >= 2,
        "the server saw the reset and the try that followed: {}",
        server.connections()
    );
    drop(server);
    remove(root.as_path());
}

/// What:
///  A fetch whose first connection is reset succeeds on its second try.
/// Why:
///  Fetch is one of the person's commands the wrapper repeats after a lost connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(relay('fetch', url).exitCode()).toBe(0);
/// ```
#[test]
fn a_fetch_is_tried_again_after_a_reset_connection() {
    let (root, seed, server) = stage("relay-reset-fetch", 1);
    let url: String = format!("http://127.0.0.1:{}/served.git", server.port());
    let arguments: Vec<OsString> = command_words(seed.as_path(), "fetch", url.as_str());
    let result = relay_when_a_transport_carries(
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        StartOwner::Person,
    )
    .expect("an HTTP fetch is relayed")
    .expect("real Git starts");
    assert_eq!(
        result.exit_code(),
        0,
        "the second try fetched the repository: {:?}",
        result
    );
    assert!(
        server.connections() >= 2,
        "the server saw the reset and the try that followed: {}",
        server.connections()
    );
    drop(server);
    remove(root.as_path());
}

/// What:
///  An ls-remote over ssh keeps the process replacement rather than getting the ssh sentence.
/// Why:
///  2026-12-18 made the typed relay cover ls-remote for HTTP(S) retry,
///  and the ssh sentence the relay prints contains the word passphrase,
///  which the terminal control forbids in a wrapper transcript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(relayWhenATransportCarries(git, ['ls-remote', 'ssh://...'], overlay, 'person')).toBeUndefined();
/// ```
#[test]
fn ls_remote_over_ssh_keeps_the_process_replacement() {
    let arguments: Vec<OsString> = vec![
        OsString::from("ls-remote"),
        OsString::from("ssh://git@127.0.0.1:2222/served.git"),
    ];
    let result = relay_when_a_transport_carries(
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        StartOwner::Person,
    );
    assert!(
        result.is_none(),
        "an ls-remote over ssh keeps the process replacement it had"
    );
}

/// What:
///  A remote update over ssh keeps the process replacement too.
/// Why:
///  It is the other command HTTP(S) added to the typed relay,
///  and over ssh it must keep the behaviour it had before the retry arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(relayWhenATransportCarries(git, ['-C', repo, 'remote', 'update'], overlay, 'person')).toBeUndefined();
/// ```
#[test]
fn remote_update_over_ssh_keeps_the_process_replacement() {
    let root: PathBuf = fixture("relay-ssh-remote-update-keeps-process");
    let seed: PathBuf = repository(root.as_path(), "seed");
    git(
        seed.as_path(),
        &[
            "remote",
            "add",
            "origin",
            "ssh://git@127.0.0.1:2222/served.git",
        ],
    );
    let arguments: Vec<OsString> = vec![
        OsString::from("-C"),
        seed.as_os_str().to_os_string(),
        OsString::from("remote"),
        OsString::from("update"),
    ];
    let result = relay_when_a_transport_carries(
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        StartOwner::Person,
    );
    assert!(
        result.is_none(),
        "a remote update over ssh keeps the process replacement it had"
    );
    remove(root.as_path());
}

/// What:
///  A missing repository's server answer is returned at once and never tried again.
/// Why:
///  The retry must cover only a lost connection,
///  never a failure the server answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(relay('ls-remote', missingUrl).exitCode()).not.toBe(0);
/// expect(server.connections()).toBe(1);
/// ```
#[test]
fn a_server_answer_is_not_tried_again() {
    let (root, seed, server) = stage("relay-no-retry-on-404", 0);
    let url: String = format!("http://127.0.0.1:{}/missing.git", server.port());
    let arguments: Vec<OsString> = command_words(seed.as_path(), "ls-remote", url.as_str());
    let result = relay_when_a_transport_carries(
        std::path::Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        StartOwner::Person,
    )
    .expect("an HTTP ls-remote is relayed")
    .expect("real Git starts");
    assert_ne!(result.exit_code(), 0, "the missing repository failed");
    assert_eq!(
        server.connections(),
        1,
        "the server's 404 was not tried again"
    );
    drop(server);
    remove(root.as_path());
}

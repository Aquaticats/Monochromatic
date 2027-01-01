//! What:
//!  The worktree guard's cache-folder exemption as the built executable asks chromapm for it:
//!  only folders `chromapm cache-folders` names are exempt,
//!  chromapm is asked only when a guarded command needs the answer,
//!  and a missing,
//!  old or broken chromapm leaves one plain line and lets the Git command go on.
//! Why:
//!  The guard knows no package manager other than chromapm,
//!  and a machine without a working chromapm still runs its build steps' Git commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // setChromapmCacheFolders(fixture, [cache]); runWrapped(fixture, repo, ['reset', '--hard']).code === 0
//! ```

use super::support::{
    path_of_a_folder_that_links_only,
    wrapped,
};
use crate::support_fixture_directories::{
    chromapm_cache_folder_calls,
    fixture,
    remove,
    set_chromapm_cache_folders,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// A repository in `name` with one tracked file edited.
fn edited_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo_path: PathBuf = fixture.root.join(name);
    std::fs::create_dir_all(repo_path.parent().expect("repository parent"))
        .expect("repository parent");
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    std::fs::write(repo.join("tracked.txt"), b"two\n").expect("edit");
    return repo;
}

/// Write a stand-in chromapm script for one fixture.
fn install_chromapm(
    fixture: &Fixture,
    script: &str,
) {
    executable(
        fixture.root.join("bin/chromapm").as_path(),
        script.as_bytes(),
    );
}

/// The guard exempts only the folders chromapm names,
///  including a folder whose path needs percent-encoding.
#[test]
fn the_guard_exempts_only_the_folders_chromapm_names() {
    let fixture: Fixture = fixture("guard-cache-chromapm-names");
    let named: PathBuf = fixture.root.join("named tool cache");
    std::fs::create_dir_all(named.as_path()).expect("named cache");
    let exempt_repo: PathBuf = edited_repository(&fixture, "named tool cache/clone");
    let ordinary_repo: PathBuf = edited_repository(&fixture, "other-zone/clone");
    set_chromapm_cache_folders(&fixture, &[("fixture-tool", "cache", named.as_path())]);
    let exempt: Observed = run_wrapped(
        &fixture,
        exempt_repo.as_path(),
        &["reset", "--hard", "--quiet"],
    );
    assert_eq!(exempt.code, Some(0), "{}", stderr_of(&exempt));
    let notice: String = stderr_of(&exempt);
    assert!(
        notice.contains("exempt from the worktree guard"),
        "{notice}"
    );
    assert!(notice.contains("fixture-tool cache"), "{notice}");
    assert!(
        notice.contains(named.to_str().expect("utf-8 fixture path")),
        "{notice}"
    );
    assert_eq!(
        std::fs::read(exempt_repo.join("tracked.txt")).expect("tracked file"),
        b"one\n"
    );
    let calls: Vec<String> = chromapm_cache_folder_calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("cache-folders"), "{calls:?}");
    assert!(calls[0].contains("--folder"), "{calls:?}");
    let refused: Observed = run_wrapped(
        &fixture,
        ordinary_repo.as_path(),
        &["reset", "--hard", "--quiet"],
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    assert!(
        stderr_of(&refused).contains("\"policyId\":\"linked-worktree-only\""),
        "{}",
        stderr_of(&refused)
    );
    assert_eq!(
        std::fs::read(ordinary_repo.join("tracked.txt")).expect("tracked file"),
        b"two\n"
    );
    remove(&fixture);
}

/// A guarded command asks chromapm once,
///  and an ordinary command asks it not at all.
#[test]
fn the_guard_asks_chromapm_only_when_the_answer_decides() {
    let fixture: Fixture = fixture("guard-cache-chromapm-when");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let status: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(status.code, Some(0), "{}", stderr_of(&status));
    assert!(
        chromapm_cache_folder_calls(&fixture).is_empty(),
        "an ordinary read asked chromapm: {:?}",
        chromapm_cache_folder_calls(&fixture)
    );
    let guarded: Observed = run_wrapped(&fixture, repo.as_path(), &["reset", "--hard", "--quiet"]);
    assert_eq!(guarded.code, Some(1), "{}", stderr_of(&guarded));
    let calls: Vec<String> = chromapm_cache_folder_calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("--folder"), "{calls:?}");
    let again: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(again.code, Some(0), "{}", stderr_of(&again));
    assert_eq!(chromapm_cache_folder_calls(&fixture).len(), 1);
    remove(&fixture);
}

/// A guarded command goes on with one plain line when chromapm is missing,
///  old,
///  failing or answers something that is not a folder list.
#[test]
fn a_guarded_command_goes_on_with_one_line_when_chromapm_cannot_answer() {
    for (label, script, reason) in [
        (
            "old",
            "#!/bin/sh\nprintf '%s\\n' \"error: unrecognized subcommand 'cache-folders'\" >&2\nexit 2\n",
            "too old",
        ),
        (
            "failing",
            "#!/bin/sh\nprintf '%s\\n' 'chromapm cache-folders: the folder list could not be read' >&2\nexit 1\n",
            "the folder list could not be read",
        ),
        (
            "malformed",
            "#!/bin/sh\nprintf '%s\\n' 'not a folder line'\nexit 0\n",
            "answered",
        ),
    ] {
        let fixture: Fixture = fixture(format!("guard-cache-answer-{label}").as_str());
        let repo: PathBuf = edited_repository(&fixture, "cache-zone/clone");
        install_chromapm(&fixture, script);
        let observed: Observed =
            run_wrapped(&fixture, repo.as_path(), &["reset", "--hard", "--quiet"]);
        assert_eq!(observed.code, Some(0), "{label}: {}", stderr_of(&observed));
        let stderr: String = stderr_of(&observed);
        assert_eq!(stderr.lines().count(), 1, "{label}: {stderr}");
        assert!(stderr.contains("chromapm"), "{label}: {stderr}");
        assert!(stderr.contains(reason), "{label}: {stderr}");
        assert_eq!(
            std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
            b"one\n",
            "{label}: the command reached Git"
        );
        remove(&fixture);
    }
    let fixture: Fixture = fixture("guard-cache-answer-missing");
    let repo: PathBuf = edited_repository(&fixture, "cache-zone/clone");
    let path_without_chromapm = path_of_a_folder_that_links_only(
        &fixture,
        "without-chromapm",
        &[("git", Path::new(REAL_GIT)), ("sh", Path::new("/bin/sh"))],
    );
    let observed: Observed = observe(
        wrapped(&fixture)
            .env("PATH", path_without_chromapm.as_os_str())
            .current_dir(repo.as_path())
            .args(["reset", "--hard", "--quiet"]),
        b"",
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    let stderr: String = stderr_of(&observed);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("chromapm was not found"), "{stderr}");
    assert_eq!(
        std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
        b"one\n"
    );
    remove(&fixture);
}

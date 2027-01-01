//! What:
//!  The worktree guard's cache-folder exemption as the built executable asks chromapm for it:
//!  only folders `chromapm cache-folders` names are exempt,
//!  chromapm is asked only when a guarded command needs the answer,
//!  and a missing,
//!  old or broken chromapm leaves one plain line and the guard stays on,
//!  exempting only a repository below a CACHEDIR.TAG-marked folder.
//! Why:
//!  The guard knows no package manager other than chromapm,
//!  and a machine without a working chromapm still runs its build steps' Git commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // setChromapmCacheFolders(fixture, [cache]); runWrapped(fixture, repo, ['reset', '--hard']).code === 0
//! ```

use super::commit::{
    remove_settled,
    run_commit,
};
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

/// The 43 bytes a CACHEDIR.TAG file must start with (<https://bford.info/cachedir/>).
const CACHEDIR_TAG_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55";

/// Write a valid CACHEDIR.TAG into `folder`.
fn mark_cache_folder(folder: &Path) {
    std::fs::create_dir_all(folder).expect("cache folder");
    std::fs::write(
        folder.join("CACHEDIR.TAG"),
        CACHEDIR_TAG_SIGNATURE.as_bytes(),
    )
    .expect("cache marker");
}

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

/// In a main checkout the guard stays on when chromapm cannot answer,
///  so reset --hard there is refused,
///  while a checkout below a CACHEDIR.TAG folder is exempt.
#[test]
fn a_guarded_command_in_a_main_checkout_is_refused_when_chromapm_cannot_answer() {
    for (label, script, reason) in [
        (
            "old",
            Some(
                "#!/bin/sh\nprintf '%s\\n' \"error: unrecognized subcommand 'cache-folders'\" >&2\nexit 2\n",
            ),
            "too old",
        ),
        (
            "failing",
            Some(
                "#!/bin/sh\nprintf '%s\\n' 'chromapm cache-folders: the folder list could not be read' >&2\nexit 1\n",
            ),
            "the folder list could not be read",
        ),
        (
            "nonsense",
            Some("#!/bin/sh\nprintf '%s\\n' 'not a folder line'\nexit 0\n"),
            "answered",
        ),
        ("missing", None, "chromapm was not found"),
    ] {
        let fixture: Fixture = fixture(format!("guard-cache-tag-{label}").as_str());
        let cache: PathBuf = fixture.root.join("cache-zone");
        mark_cache_folder(cache.as_path());
        let tagged_repo: PathBuf = edited_repository(&fixture, "cache-zone/clone");
        let main_repo: PathBuf = edited_repository(&fixture, "main-checkout");
        if let Some(text) = script {
            install_chromapm(&fixture, text);
        }
        let mut main_command = wrapped(&fixture);
        let mut tagged_command = wrapped(&fixture);
        if script.is_none() {
            let path_without_chromapm = path_of_a_folder_that_links_only(
                &fixture,
                "without-chromapm",
                &[("git", Path::new(REAL_GIT)), ("sh", Path::new("/bin/sh"))],
            );
            main_command.env("PATH", path_without_chromapm.as_os_str());
            tagged_command.env("PATH", path_without_chromapm.as_os_str());
        }
        let refused: Observed = observe(
            main_command
                .current_dir(main_repo.as_path())
                .args(["reset", "--hard", "--quiet"]),
            b"",
        );
        assert_eq!(refused.code, Some(1), "{label}: {}", stderr_of(&refused));
        assert!(
            stderr_of(&refused).contains("\"policyId\":\"linked-worktree-only\""),
            "{label}: {}",
            stderr_of(&refused)
        );
        assert!(
            stderr_of(&refused).contains("the guard stays on and exempts only a repository below a folder marked by CACHEDIR.TAG"),
            "{label}: {}",
            stderr_of(&refused)
        );
        assert!(
            stderr_of(&refused).contains(reason),
            "{label}: {}",
            stderr_of(&refused)
        );
        assert_eq!(
            std::fs::read(main_repo.join("tracked.txt")).expect("tracked file"),
            b"two\n",
            "{label}: the refused command changed nothing"
        );
        let exempt: Observed = observe(
            tagged_command
                .current_dir(tagged_repo.as_path())
                .args(["checkout", "--force", "--quiet", "HEAD"]),
            b"",
        );
        assert_eq!(exempt.code, Some(0), "{label}: {}", stderr_of(&exempt));
        assert!(
            stderr_of(&exempt).contains("CACHEDIR.TAG cache marker"),
            "{label}: {}",
            stderr_of(&exempt)
        );
        assert_eq!(
            std::fs::read(tagged_repo.join("tracked.txt")).expect("tracked file"),
            b"one\n",
            "{label}: the tagged cache checkout reached Git"
        );
        remove(&fixture);
    }
}

/// A tag with other bytes,
///  a tag that is a link and a tag that is a folder exempt nothing.
#[test]
fn a_cache_marker_with_other_bytes_a_link_or_a_folder_exempts_nothing() {
    let cases: [(&str, fn(&Path)); 3] = [
        ("other-bytes", |folder: &Path| {
            std::fs::write(
                folder.join("CACHEDIR.TAG"),
                b"Signature: 8a477f597d28d172789f06886806bc54",
            )
            .expect("other bytes tag");
        }),
        ("link", |folder: &Path| {
            let target: PathBuf = folder.parent().expect("parent").join("real-tag");
            std::fs::write(target.as_path(), CACHEDIR_TAG_SIGNATURE.as_bytes())
                .expect("link target tag");
            std::os::unix::fs::symlink(target.as_path(), folder.join("CACHEDIR.TAG"))
                .expect("tag link");
        }),
        ("folder", |folder: &Path| {
            std::fs::create_dir(folder.join("CACHEDIR.TAG")).expect("tag folder");
        }),
    ];
    for (label, make_tag) in cases {
        let fixture: Fixture = fixture(format!("guard-cache-bad-tag-{label}").as_str());
        let cache: PathBuf = fixture.root.join("cache-zone");
        std::fs::create_dir_all(cache.as_path()).expect("cache folder");
        make_tag(cache.as_path());
        let repo: PathBuf = edited_repository(&fixture, "cache-zone/clone");
        install_chromapm(
            &fixture,
            "#!/bin/sh\nprintf '%s\\n' \"error: unrecognized subcommand 'cache-folders'\" >&2\nexit 2\n",
        );
        let observed: Observed =
            run_wrapped(&fixture, repo.as_path(), &["reset", "--hard", "--quiet"]);
        assert_eq!(observed.code, Some(1), "{label}: {}", stderr_of(&observed));
        assert!(
            stderr_of(&observed).contains("\"policyId\":\"linked-worktree-only\""),
            "{label}: {}",
            stderr_of(&observed)
        );
        assert_eq!(
            std::fs::read(repo.join("tracked.txt")).expect("tracked file"),
            b"two\n",
            "{label}: the refused command changed nothing"
        );
        remove(&fixture);
    }
}

/// A repository below a chromapm-named cache folder commits as it does on main.
#[test]
fn an_exempt_repository_commits_as_on_main() {
    let fixture: Fixture = fixture("guard-cache-commit");
    let cache: PathBuf = fixture.root.join("cache-zone");
    std::fs::create_dir_all(cache.as_path()).expect("cache folder");
    let repo: PathBuf = repository(&fixture, OsStr::new("cache-zone/repo"));
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("tracked file");
    git(&fixture, repo.as_path(), &["add", "--", "tracked.txt"]);
    set_chromapm_cache_folders(&fixture, &[("fixture-tool", "cache", cache.as_path())]);
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=tracked", "--", "tracked.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    let shown: std::process::Output = git(&fixture, repo.as_path(), &["show", "HEAD:tracked.txt"]);
    assert_eq!(shown.stdout, b"one\n");
    remove_settled(&fixture);
}

/// A bare repository below a cache folder is judged outside a worktree as on main,
///  so a shared remote setting write is not refused there.
#[test]
fn a_bare_repository_below_a_cache_folder_is_answered_as_on_main() {
    let fixture: Fixture = fixture("guard-cache-bare");
    let cache: PathBuf = fixture.root.join("cache-zone");
    std::fs::create_dir_all(cache.as_path()).expect("cache folder");
    let bare: PathBuf = fixture.root.join("cache-zone/bare.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--bare",
            "--quiet",
            bare.to_str().expect("utf-8 fixture path"),
        ],
    );
    git(
        &fixture,
        bare.as_path(),
        &["remote", "add", "origin", "https://example.invalid/one.git"],
    );
    set_chromapm_cache_folders(&fixture, &[("fixture-tool", "cache", cache.as_path())]);
    let changed: Observed = run_wrapped(
        &fixture,
        bare.as_path(),
        &[
            "remote",
            "set-url",
            "origin",
            "https://example.invalid/two.git",
        ],
    );
    assert_eq!(changed.code, Some(0), "{}", stderr_of(&changed));
    let value: std::process::Output = git(
        &fixture,
        bare.as_path(),
        &["config", "--get", "remote.origin.url"],
    );
    assert_eq!(
        String::from_utf8_lossy(value.stdout.as_slice()).trim(),
        "https://example.invalid/two.git"
    );
    remove(&fixture);
}

//! Controls for the Git version check:
//!  the `git version` parser,
//!  the message,
//!  and the answer of a real `git version` run through a fixture executable that prints a chosen release.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::{
    BinaryIdentity,
    VERSION_KIND,
    binary_identity,
    cache_directory,
    file_tag,
    store_version_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::copy_git;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::OnceLock;

/// The release lines `git version` prints,
///  with the release each one carries.
#[test]
fn release_numbers_are_read_from_plain_and_suffixed_output() {
    assert_eq!(parse_git_version(b"git version 2.56.0\n"), Some((2, 56, 0)));
    assert_eq!(
        parse_git_version(b"git version 2.56.0.windows.1\n"),
        Some((2, 56, 0))
    );
    assert_eq!(
        parse_git_version(b"git version 2.56.0-rc1\n"),
        Some((2, 56, 0))
    );
    assert_eq!(
        parse_git_version(b"git version 2.56.0a\n"),
        Some((2, 56, 0))
    );
    assert_eq!(parse_git_version(b"git version 2.55.9\n"), Some((2, 55, 9)));
    assert_eq!(
        parse_git_version(b"git version 10.0.12 extra\n"),
        Some((10, 0, 12))
    );
}

/// Output that is not a `git version` line,
///  or whose numbers are missing or not numeric,
///  is refused.
#[test]
fn unreadable_version_output_is_refused() {
    assert_eq!(parse_git_version(b""), None);
    assert_eq!(parse_git_version(b"version 2.56.0\n"), None);
    assert_eq!(parse_git_version(b"git version 2.56\n"), None);
    assert_eq!(parse_git_version(b"git version x.56.0\n"), None);
    assert_eq!(parse_git_version(b"git version 2.56.x\n"), None);
    assert_eq!(parse_git_version(b"git version \n"), None);
    assert_eq!(parse_git_version(&[0xff, 0xfe, 0x00]), None);
}

/// The minimum is the release the test image's Git has now,
/// and it is inclusive:
/// that release and every later one draw no warning,
/// every earlier one does.
#[test]
fn the_minimum_is_inclusive() {
    assert_eq!(MINIMUM_GIT_VERSION, (2, 56, 0));
    assert!((2, 56, 0) >= MINIMUM_GIT_VERSION);
    assert!((2, 57, 0) >= MINIMUM_GIT_VERSION);
    assert!((3, 0, 0) >= MINIMUM_GIT_VERSION);
    assert!((2, 55, 9) < MINIMUM_GIT_VERSION);
    assert!((2, 50, 0) < MINIMUM_GIT_VERSION);
}

/// The message for a Git whose release cannot be read names the Git that was asked,
/// what it reported,
/// and the remedy;
/// it does not claim a release is too old.
#[test]
fn the_unreadable_message_names_the_git_and_the_remedy() {
    let context: GitContext = git_context();
    let message: String = unsupported_message(&context, "an unreadable version \"hello\"");
    assert!(message.contains("/usr/bin/git"));
    assert!(message.contains("an unreadable version"));
    assert!(message.contains("Point the wrapper at a working Git"));
    assert!(!message.contains("or newer"));
}

/// Build a fixture Git that answers `git version` with `line` and exits with success.
#[cfg(unix)]
fn fake_git(
    name: &str,
    line: &str,
) -> (PathBuf, GitContext) {
    let root: PathBuf = fixture(name);
    let path: PathBuf = root.join("git");
    executable(
        path.as_path(),
        format!("#!/bin/sh\necho '{line}'\n").as_bytes(),
    );
    let context: GitContext = GitContext {
        real_git: path.clone(),
        overlay: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    return (root, context);
}

/// A real `git version` run through the production runner reports the release it prints,
/// and the minimum itself is accepted.
#[test]
#[cfg(unix)]
fn a_supported_release_is_accepted() {
    let (root, context): (PathBuf, GitContext) =
        fake_git("git-version-supported", "git version 2.56.0");
    assert_eq!(ask_git_version(&context), Ok(MINIMUM_GIT_VERSION));
    remove(root.as_path());
}

/// A release before the minimum is not refused:
/// the check answers with the release the Git reported,
/// so the command runs as usual,
/// and the warning names what was found.
#[test]
#[cfg(unix)]
fn an_older_release_is_accepted() {
    let (root, context): (PathBuf, GitContext) =
        fake_git("git-version-older", "git version 2.54.0");
    assert_eq!(ask_git_version(&context), Ok((2, 54, 0)));
    remove(root.as_path());
}

/// The warning for an older Git names the Git that was found,
/// the release it reported,
/// the oldest release without a warning,
/// and that the command continues;
/// a Git at or above the minimum draws none.
#[test]
fn an_older_release_draws_a_warning_that_names_both_releases() {
    let context: GitContext = git_context();
    let warning: String =
        older_git_warning(&context, (2, 54, 0)).expect("2.54.0 is older than the minimum");
    assert!(warning.contains("/usr/bin/git"), "{warning}");
    assert!(warning.contains("2.54.0"), "{warning}");
    assert!(
        warning.contains(
            format!(
                "{}.{}.{}",
                MINIMUM_GIT_VERSION.0, MINIMUM_GIT_VERSION.1, MINIMUM_GIT_VERSION.2
            )
            .as_str()
        ),
        "{warning}"
    );
    assert!(warning.contains("continues"), "{warning}");
    assert!(warning.ends_with('\n'), "{warning}");
    assert_eq!(older_git_warning(&context, MINIMUM_GIT_VERSION), None);
    assert_eq!(
        older_git_warning(
            &context,
            (MINIMUM_GIT_VERSION.0, MINIMUM_GIT_VERSION.1 + 1, 0)
        ),
        None
    );
    assert_eq!(
        older_git_warning(&context, (MINIMUM_GIT_VERSION.0 + 1, 0, 0)),
        None
    );
}

/// A `git version` answer that cannot be read is refused and shows what was printed.
#[test]
#[cfg(unix)]
fn an_unreadable_answer_is_refused() {
    let (root, context): (PathBuf, GitContext) = fake_git("git-version-unreadable", "hello");
    let refusal: String = ask_git_version(&context).expect_err("unreadable output must be refused");
    assert!(refusal.contains("an unreadable version"));
    assert!(refusal.contains("hello"));
    remove(root.as_path());
}

/// A Git that cannot start is refused,
///  naming the failure,
///  and nothing is guessed.
#[test]
fn a_missing_git_is_refused() {
    let root: PathBuf = fixture("git-version-missing");
    let context: GitContext = GitContext {
        real_git: root.join("no-such-git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let refusal: String = ask_git_version(&context).expect_err("a missing Git must be refused");
    assert!(refusal.contains("nothing ("));
    remove(root.as_path());
}

/// Asks made by the counting fixture,
///  so the controls can prove how many Git processes were run.
static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// A version answer that counts its calls and reports a supported release.
fn counting_supported(_context: &GitContext) -> Result<(u64, u64, u64), String> {
    ASKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    return Ok(MINIMUM_GIT_VERSION);
}

/// The first answer is kept,
///  so later dependent steps in the same process never ask Git again.
#[test]
fn the_answer_is_asked_once_and_then_reused() {
    let cell: OnceLock<Result<(u64, u64, u64), String>> = OnceLock::new();
    let context: GitContext = git_context();
    let before: usize = ASKS.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        check_once(&cell, &context, counting_supported),
        Ok(MINIMUM_GIT_VERSION)
    );
    assert_eq!(
        check_once(&cell, &context, counting_supported),
        Ok(MINIMUM_GIT_VERSION)
    );
    assert_eq!(ASKS.load(std::sync::atomic::Ordering::SeqCst) - before, 1);
}

/// A refusal is kept as well,
///  so an unsupported Git is reported the same way every time.
#[test]
fn a_refusal_is_reused_without_asking_again() {
    fn refused(context: &GitContext) -> Result<(u64, u64, u64), String> {
        return Err(unsupported_message(context, "version 2.55.0"));
    }
    let cell: OnceLock<Result<(u64, u64, u64), String>> = OnceLock::new();
    let context: GitContext = git_context();
    let first: Result<(u64, u64, u64), String> = check_once(&cell, &context, refused);
    let second: Result<(u64, u64, u64), String> = check_once(&cell, &context, counting_supported);
    assert_eq!(first, second);
    assert!(first.expect_err("refused").contains("version 2.55.0"));
}

/// The process-wide check answers what Git reports,
/// not a constant:
/// it equals a direct query of the same Git.
#[test]
fn the_process_check_answers_what_git_reports() {
    let context: GitContext = git_context();
    let direct: Result<GitRelease, String> = ask_git_version(&context);
    let checked: Result<GitRelease, String> = check_git_version(&context);
    assert_eq!(checked, direct);
    // What: whether the host Git gave a readable release.
    // Why:  the wrapper warns about an older Git instead of refusing it, so this control checks only that the answer is readable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(checked.ok).toBeDefined();
    // ```
    assert!(checked.is_ok(), "the host Git reports a readable release");
}

/// A context whose Git is the executable at `path`.
fn context_for(path: &Path) -> GitContext {
    return GitContext {
        real_git: path.to_path_buf(),
        ..GitContext::for_a_control_fixture()
    };
}

/// The cache directory of a fixture,
///  two levels below the root so its parent does not exist yet.
fn cache_in(root: &Path) -> PathBuf {
    return root.join("xdg").join("monochromatic-git-policy-cli");
}

/// The text of the host Git's answer,
/// as the version check parses it.
fn host_release() -> (u64, u64, u64) {
    return ask_git_version(&GitContext::for_a_control_fixture())
        .expect("the host Git is supported");
}

/// Record `text` for the executable at `path` so a later hit is visible by its text.
fn plant(
    cache: &Path,
    path: &Path,
    text: &str,
) {
    let identity: BinaryIdentity = binary_identity(path).expect("identity");
    store_version_text(cache, &identity, text.as_bytes());
}

/// A miss runs Git and records its text;
///  the next ask is answered by the cache alone,
/// shown by a planted text that no Git prints.
#[test]
#[cfg(unix)]
fn a_miss_is_recorded_and_the_next_ask_hits() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_miss_is_recorded_and_the_next_ask_hits",
        || {
            let root: PathBuf = fixture("version-cache-hit");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            let cache: PathBuf = cache_in(root.as_path());
            let context: GitContext = context_for(git_copy.as_path());
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok(host_release())
            );
            assert!(std::fs::read_dir(&cache).expect("recorded").count() == 1);
            plant(cache.as_path(), git_copy.as_path(), "git version 9.8.7\n");
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok((9, 8, 7))
            );
            remove(root.as_path());
        },
    );
}

/// The cache directory is private to the user and its file is not readable by others.
#[test]
#[cfg(unix)]
fn the_cache_is_private() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(module_path!(), "the_cache_is_private", || {
        use std::os::unix::fs::PermissionsExt;
        let root: PathBuf = fixture("version-cache-private");
        let git_copy: PathBuf = copy_git(root.as_path(), "git");
        let cache: PathBuf = cache_in(root.as_path());
        assert_eq!(
            ask_git_version_cached(&context_for(git_copy.as_path()), Some(cache.as_path())),
            Ok(host_release())
        );
        let directory_mode: u32 = std::fs::metadata(&cache)
            .expect("recorded")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(directory_mode, 0o700);
        for entry in std::fs::read_dir(&cache).expect("recorded") {
            let file_mode: u32 = entry
                .expect("entry")
                .metadata()
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(file_mode, 0o600);
        }
        remove(root.as_path());
    });
}

/// An executable replaced by another file at the same path is noticed:
///  the planted answer of the old file is not returned.
#[test]
#[cfg(unix)]
fn a_replaced_executable_is_noticed() {
    // The fixture Git this body copies twice and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(module_path!(), "a_replaced_executable_is_noticed", || {
        let root: PathBuf = fixture("version-cache-replaced");
        let git_copy: PathBuf = copy_git(root.as_path(), "git");
        let cache: PathBuf = cache_in(root.as_path());
        let context: GitContext = context_for(git_copy.as_path());
        plant(cache.as_path(), git_copy.as_path(), "git version 9.8.7\n");
        assert_eq!(
            ask_git_version_cached(&context, Some(cache.as_path())),
            Ok((9, 8, 7))
        );
        // A new file of the same size and content moves into place: only the inode and times differ.
        let replacement: PathBuf = copy_git(root.as_path(), "git.new");
        std::fs::rename(&replacement, &git_copy).expect("fixture");
        assert_eq!(
            ask_git_version_cached(&context, Some(cache.as_path())),
            Ok(host_release())
        );
        remove(root.as_path());
    });
}

/// A file rewritten in place with other content is noticed by its size.
#[test]
#[cfg(unix)]
fn an_executable_rewritten_with_other_size_is_noticed() {
    // The fixture Git this body copies over and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_executable_rewritten_with_other_size_is_noticed",
        || {
            let root: PathBuf = fixture("version-cache-size");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            let cache: PathBuf = cache_in(root.as_path());
            let context: GitContext = context_for(git_copy.as_path());
            plant(cache.as_path(), git_copy.as_path(), "git version 9.8.7\n");
            // The same file (same inode), now another program.
            std::fs::copy("/usr/bin/true", &git_copy).expect("fixture");
            let answer: Result<GitRelease, String> =
                ask_git_version_cached(&context, Some(cache.as_path()));
            let message: String = answer.expect_err("the replaced program prints no version");
            assert!(message.contains("an unreadable version"), "{message}");
            remove(root.as_path());
        },
    );
}

/// A file rewritten in place to the same size with its modification time put back is noticed by its change time.
#[test]
#[cfg(unix)]
fn a_same_size_rewrite_with_the_old_mtime_is_noticed() {
    // The fixture Git this body rewrites and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_same_size_rewrite_with_the_old_mtime_is_noticed",
        || {
            let root: PathBuf = fixture("version-cache-ctime");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            let cache: PathBuf = cache_in(root.as_path());
            let context: GitContext = context_for(git_copy.as_path());
            plant(cache.as_path(), git_copy.as_path(), "git version 9.8.7\n");
            let before: std::fs::Metadata = std::fs::metadata(&git_copy).expect("fixture");
            let inode: u64 = std::os::unix::fs::MetadataExt::ino(&before);
            let bytes: Vec<u8> = std::fs::read(&git_copy).expect("fixture");
            std::fs::write(&git_copy, bytes.as_slice()).expect("fixture");
            {
                // The handle is closed at the end of this block: Linux refuses to run a file open for writing.
                let file: std::fs::File = std::fs::OpenOptions::new()
                    .write(true)
                    .open(&git_copy)
                    .expect("fixture");
                file.set_modified(before.modified().expect("fixture"))
                    .expect("fixture");
            }
            let after: std::fs::Metadata = std::fs::metadata(&git_copy).expect("fixture");
            assert_eq!(
                std::os::unix::fs::MetadataExt::ino(&after),
                inode,
                "the same file"
            );
            assert_eq!(after.len(), before.len());
            assert_eq!(
                after.modified().expect("fixture"),
                before.modified().expect("fixture")
            );
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok(host_release())
            );
            remove(root.as_path());
        },
    );
}

/// An entry that is garbage,
///  in another layout,
///  of another identity,
///  too permissive,
///  a link or a directory is ignored,
///  and Git is asked.
#[test]
#[cfg(unix)]
fn stale_or_foreign_entries_are_not_trusted() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "stale_or_foreign_entries_are_not_trusted",
        || {
            use std::os::unix::fs::PermissionsExt;
            let root: PathBuf = fixture("version-cache-foreign");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            let cache: PathBuf = cache_in(root.as_path());
            let context: GitContext = context_for(git_copy.as_path());
            let identity: BinaryIdentity = binary_identity(git_copy.as_path()).expect("identity");
            plant(cache.as_path(), git_copy.as_path(), "git version 9.8.7\n");
            let entry: PathBuf = std::fs::read_dir(&cache)
                .expect("planted")
                .next()
                .expect("one entry")
                .expect("entry")
                .path();
            let good: Vec<u8> = std::fs::read(&entry).expect("planted");
            let mut cases: Vec<(&str, Vec<u8>)> = Vec::new();
            cases.push(("garbage", b"\x00\xff garbage".to_vec()));
            cases.push(("empty", Vec::new()));
            cases.push((
                "other layout",
                String::from_utf8_lossy(&good)
                    .replace("cache 1", "cache 2")
                    .into_bytes(),
            ));
            cases.push((
                "other identity",
                String::from_utf8_lossy(&good)
                    .replace(identity.text.as_str(), "other\t1\t2.3\t4.5\t6\t7")
                    .into_bytes(),
            ));
            cases.push((
                "unparseable text",
                String::from_utf8_lossy(&good)
                    .replace("git version 9.8.7", "hello")
                    .into_bytes(),
            ));
            cases.push((
                "identity only",
                format!("{}{}", file_tag(VERSION_KIND), identity.text).into_bytes(),
            ));
            for (label, bytes) in cases {
                std::fs::remove_file(&entry).expect("fixture");
                std::fs::write(&entry, bytes).expect("fixture");
                std::fs::set_permissions(&entry, std::fs::Permissions::from_mode(0o600))
                    .expect("fixture");
                assert_eq!(
                    ask_git_version_cached(&context, Some(cache.as_path())),
                    Ok(host_release()),
                    "{label}"
                );
            }
            // A readable-by-others entry, a link and a directory in the entry's place.
            std::fs::remove_file(&entry).expect("fixture");
            std::fs::write(&entry, &good).expect("fixture");
            std::fs::set_permissions(&entry, std::fs::Permissions::from_mode(0o644))
                .expect("fixture");
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok(host_release()),
                "mode 0644"
            );
            std::fs::remove_file(&entry).expect("fixture");
            std::fs::write(root.join("target"), &good).expect("fixture");
            std::fs::set_permissions(root.join("target"), std::fs::Permissions::from_mode(0o600))
                .expect("fixture");
            std::os::unix::fs::symlink(root.join("target"), &entry).expect("fixture");
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok(host_release()),
                "link"
            );
            std::fs::remove_file(&entry).expect("fixture");
            std::fs::create_dir(&entry).expect("fixture");
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok(host_release()),
                "directory"
            );
            remove(root.as_path());
        },
    );
}

/// A cached text that parses as a release before the minimum is accepted like a live answer:
/// it is a release,
/// not a refusal.
#[test]
#[cfg(unix)]
fn a_cached_old_release_is_accepted_like_a_live_one() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_cached_old_release_is_accepted_like_a_live_one",
        || {
            let root: PathBuf = fixture("version-cache-old");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            let cache: PathBuf = cache_in(root.as_path());
            let context: GitContext = context_for(git_copy.as_path());
            plant(cache.as_path(), git_copy.as_path(), "git version 2.54.0\n");
            assert_eq!(
                ask_git_version_cached(&context, Some(cache.as_path())),
                Ok((2, 54, 0))
            );
            remove(root.as_path());
        },
    );
}

/// Without a cache directory,
///  or for a script,
///  Git is asked every time and nothing is written.
#[test]
#[cfg(unix)]
fn without_a_cache_or_an_identity_nothing_is_recorded() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "without_a_cache_or_an_identity_nothing_is_recorded",
        || {
            let root: PathBuf = fixture("version-cache-none");
            let git_copy: PathBuf = copy_git(root.as_path(), "git");
            assert_eq!(
                ask_git_version_cached(&context_for(git_copy.as_path()), None),
                Ok(host_release())
            );
            let script_root: PathBuf = root.join("script");
            std::fs::create_dir(&script_root).expect("fixture");
            let script: PathBuf = script_root.join("git");
            executable(script.as_path(), b"#!/bin/sh\necho 'git version 2.56.0'\n");
            let cache: PathBuf = cache_in(root.as_path());
            assert_eq!(
                ask_git_version_cached(&context_for(script.as_path()), Some(cache.as_path())),
                Ok((2, 56, 0))
            );
            assert!(!cache.exists());
            remove(root.as_path());
        },
    );
}

/// A refusal is not recorded:
///  an executable that prints nothing leaves no entry.
#[test]
#[cfg(unix)]
fn a_failed_answer_is_not_recorded() {
    // The fixture Git this body copies and starts is written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(module_path!(), "a_failed_answer_is_not_recorded", || {
        let root: PathBuf = fixture("version-cache-failed");
        let program: PathBuf = root.join("git");
        std::fs::copy("/usr/bin/true", &program).expect("fixture");
        let cache: PathBuf = cache_in(root.as_path());
        let refusal: String =
            ask_git_version_cached(&context_for(program.as_path()), Some(cache.as_path()))
                .expect_err("no version");
        assert!(refusal.contains("an unreadable version"), "{refusal}");
        let recorded: usize = std::fs::read_dir(&cache)
            .map(|entries| {
                return entries.count();
            })
            .unwrap_or(0);
        assert_eq!(recorded, 0);
        remove(root.as_path());
    });
}

/// The cached answer equals the live answer for the host Git.
#[test]
#[cfg(unix)]
fn the_cached_answer_equals_the_live_answer() {
    let root: PathBuf = fixture("version-cache-equal");
    let cache: PathBuf = cache_in(root.as_path());
    let live: Result<GitRelease, String> = ask_git_version(&GitContext::for_a_control_fixture());
    let first: Result<GitRelease, String> =
        ask_git_version_cached(&GitContext::for_a_control_fixture(), Some(cache.as_path()));
    let second: Result<GitRelease, String> =
        ask_git_version_cached(&GitContext::for_a_control_fixture(), Some(cache.as_path()));
    assert_eq!(first, live);
    assert_eq!(second, live);
    remove(root.as_path());
}

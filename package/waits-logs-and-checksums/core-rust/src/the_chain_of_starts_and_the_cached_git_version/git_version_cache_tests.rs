//! Controls for the Git version cache's identity and cache folder:
//!  the identity of an executable,
//!  and the folder its environment names.
//!  Every control that copies a fixture Git hands its body to `run_the_body_in_a_child_of_its_own`,
//!  so it is the only test of the process that writes that file (issue 6517).

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::copy_git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;

/// A compiled executable named `git` has an identity,
/// and the identity names its canonical path.
#[test]
#[cfg(unix)]
fn a_compiled_git_has_an_identity() {
    // What:     `run_the_body_in_a_child_of_its_own(module_path!(), name, body)` starts this test binary
    //           on this one test, in a process of its own, and runs `body` there; `module_path!()` is
    //           `waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::tests`, and the starter drops the crate's own first
    //           segment to name the test the way libtest prints it.
    //           `|| { .. }` is a closure: a block of code handed over as a value, which the starter
    //           calls once in the child and this parent never calls at all.
    // Why:      the fixture Git this body copies is opened for writing by whichever process runs the
    //           copy, and `execve` refuses a file open for writing anywhere; a `fork` by another thread
    //           of a threaded run copies that descriptor into a child that keeps it until its own exec,
    //           so the start below fails with `ETXTBSY` unless this body is the process's only test
    //           (issue 6517, measured: run 3 and run 4 of eight threaded runs of this module failed one
    //           control each, and a traced run named the forked child of another test as the holder).
    // Gotcha:   everything the body needs is made inside it, because nothing before this call runs in
    //           the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheBodyInAChildOfItsOwn(modulePath, 'a_compiled_git_has_an_identity', () => {
    //   const root = fixture('version-cache-identity');
    //   // ... the body ...
    // });
    // ```
    run_the_body_in_a_child_of_its_own(module_path!(), "a_compiled_git_has_an_identity", || {
        let root: PathBuf = fixture("version-cache-identity");
        let git_copy: PathBuf = copy_git(root.as_path(), "git");
        let identity: BinaryIdentity = binary_identity(git_copy.as_path()).expect("identity");
        assert_eq!(identity.path, git_copy.to_str().expect("fixture"));
        assert!(identity.text.starts_with(identity.path.as_str()));
        assert_eq!(binary_identity(git_copy.as_path()), Some(identity.clone()));
        remove(root.as_path());
    });
}

/// A script,
///  an executable of another name,
///  and a link whose target is not named `git` have no identity:
///  their answer is not a property of their own bytes.
#[test]
#[cfg(unix)]
fn scripts_and_shims_have_no_identity() {
    // The fixture executables this body copies are written here, so the body runs in a child of its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "scripts_and_shims_have_no_identity",
        || {
            let root: PathBuf = fixture("version-cache-shims");
            let script: PathBuf = root.join("git");
            executable(script.as_path(), b"#!/bin/sh\necho 'git version 2.56.0'\n");
            assert_eq!(binary_identity(script.as_path()), None);

            let other: PathBuf = copy_git(root.as_path(), "dispatcher");
            assert_eq!(binary_identity(other.as_path()), None);
            std::fs::create_dir(root.join("shims")).expect("fixture");
            std::os::unix::fs::symlink(&other, root.join("shims").join("git")).expect("fixture");
            assert_eq!(
                binary_identity(root.join("shims").join("git").as_path()),
                None
            );

            std::fs::create_dir(root.join("real")).expect("fixture");
            let real: PathBuf = copy_git(root.join("real").as_path(), "git");
            std::os::unix::fs::symlink(&real, root.join("shims").join("alias")).expect("fixture");
            std::fs::create_dir(root.join("links")).expect("fixture");
            std::os::unix::fs::symlink(&real, root.join("links").join("git")).expect("fixture");
            let through_link: BinaryIdentity =
                binary_identity(root.join("links").join("git").as_path()).expect("identity");
            assert_eq!(through_link.path, real.to_str().expect("fixture"));
            assert_eq!(binary_identity(root.join("missing").as_path()), None);
            remove(root.as_path());
        },
    );
}

/// The location follows the injected environment:
///  an absolute `XDG_CACHE_HOME`,
///  else `.cache` under `HOME`,
///  else none.
#[test]
fn the_location_follows_the_environment() {
    let pair = |name: &str, value: &str| {
        return (OsString::from(name), OsString::from(value));
    };
    assert_eq!(
        cache_directory(&[
            pair("XDG_CACHE_HOME", "/xdg"),
            pair("HOME", control_home("a", ""))
        ]),
        Some(PathBuf::from("/xdg/monochromatic-git-policy-cli"))
    );
    assert_eq!(
        cache_directory(&[
            pair("XDG_CACHE_HOME", "relative"),
            pair("HOME", control_home("a", ""))
        ]),
        Some(PathBuf::from(control_home(
            "a",
            ".cache/monochromatic-git-policy-cli"
        )))
    );
    assert_eq!(
        cache_directory(&[pair("HOME", control_home("a", ""))]),
        Some(PathBuf::from(control_home(
            "a",
            ".cache/monochromatic-git-policy-cli"
        )))
    );
    assert_eq!(cache_directory(&[pair("HOME", "")]), None);
    assert_eq!(cache_directory(&[]), None);
}

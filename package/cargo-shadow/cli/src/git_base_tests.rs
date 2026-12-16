//! The unit tests of the choice of the trust base,
//! against real throwaway git repositories.

// What:     `use path::Name;` imports names from another module or crate so they can be used unqualified in this file. `::` separates the path segments; `{A, B}` imports several names at once.
// Why:      The code below names these items directly instead of spelling their full paths each time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Name } from './module.ts';
// ```
// What:     `PathBuf` is an owned file path and `&Path` the borrowed view of one (the same pair as `String` and `&str`).
// Why:      Joined or stored paths are owned; paths passed in are borrowed.
//
// In TS you'd write (pseudocode):
// ```ts
// // TS has one type for this: string
// ```
use std::path::{
    Path,
    PathBuf,
};
// Imports `std::process::Command`.
use std::process::Command;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The control below names the bound it gives its stand-in program.
use std::time::Duration;

use crate::crates::CATALOG_ROOT_CRATE_DIR;
// Imports `crate::git_base::{
// LockBaseRead, git_lock_reader_at, git_lock_reader_within, resol...`.
use crate::git_base::{
    LockBaseRead,
    git_lock_reader_at,
    git_lock_reader_within,
    resolve_trust_base,
};
// Imports `crate::test_scratch::scratch`.
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
// Imports `crate::test_scratch::scratch`.
use crate::test_scratch::scratch;
// Imports `crate::constants::WARNING_LEAD`, the lead of every line this crate marks as a warning.
use crate::constants::{
    LOCKFILE_NAME,
    WARNING_LEAD,
};

/// The system git,
/// not the `git` on PATH:
/// that one may be a policy wrapper that refuses a bare `git commit` in a fixture,
/// or a call from a folder below the repository root.
const SYSTEM_GIT: &str = "/usr/bin/git";

/// Tests for a grouped read that share the real Git fixtures in this module.
#[path = "git_base_lockfiles_in_a_group_tests.rs"]
mod git_base_lockfiles_in_a_group_tests;

fn git(
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output = Command::new(SYSTEM_GIT)
        .args([
            "-c",
            "user.name=tester",
            "-c",
            "user.email=tester@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(arguments)
        .current_dir(directory)
        .output()
        // What:     `.unwrap_or(x)`, `.unwrap_or_default()` and `.unwrap_or_else(f)` take the value out of an `Option`/`Result` or use a fallback (a given value, the type's empty value, or the result of a function). `.unwrap()`/`.expect()` instead stop the program on absence.
        // Why:      A missing value or a failure becomes a deliberate default here instead of an error.
        // Gotcha:   `unwrap_or*` on a `Result` silently drops its error value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value ?? fallback
        // ```
        .expect("start git");
    // Borrow `&output.stderr`: lends the value without copying or giving it away.
    // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
    // Why:      Text building and printing are written as one call instead of string concatenation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `..${x}..`   // template literal
    // console.error(text);   // eprintln!
    // [a, b]            // vec![a, b]
    // ```
    // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
    // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: string
    // ```
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Borrow `&output.stdout`: lends the value without copying or giving it away.
    // What:     `.to_string()` (also `.to_owned()`, `String::from`) copies borrowed or displayable text into a new owned `String` (sibling: `&str`, a borrowed view that owns nothing).
    // Why:      A struct field or a returned value must own its text because it may outlive the place the text came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // String(value)  // JS strings are always owned values
    // ```
    return String::from_utf8_lossy(&output.stdout).trim().to_string();
}

/// A repository whose branch `main` tracks a bare remote at its first commit and has one more commit that was not pushed.
/// Returns the working directory,
/// the pushed commit and the local-only commit.
fn repository_ahead_of_its_upstream() -> (tempfile::TempDir, PathBuf, String, String) {
    let root = scratch();
    // Typed binding: `remote: PathBuf`.
    let remote: PathBuf = root.path().join("remote.git");
    // Typed binding: `work: PathBuf`.
    let work: PathBuf = root.path().join("work");
    // Borrow `&remote`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::create_dir_all(&remote).expect("remote dir");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::create_dir_all(work.join("package/a/one")).expect("work dir");
    // Borrow `&remote`: lends the value without copying or giving it away.
    // What:     `Vec<T>` is an owned growable list; the siblings are `&[T]`, a borrowed view of a list, and `[T; N]`, a fixed-size array.
    // Why:      The list is built or returned here, so `Vec<T>` and not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    git(&remote, &["init", "--bare", "--quiet"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["init", "--quiet"]);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(work.join("package/a/one/Cargo.lock"), "pushed lock\n").expect("lock");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["add", "--", "package/a/one/Cargo.lock"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["commit", "--quiet", "-m", "pushed"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    git(
        &work,
        &["remote", "add", "origin", remote.to_str().expect("utf8")],
    );
    // Borrow `&work`: lends the value without copying or giving it away.
    git(
        &work,
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    // Borrow `&work`: lends the value without copying or giving it away.
    // Typed binding: `pushed: String`.
    let pushed: String = git(&work, &["rev-parse", "HEAD"]);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(work.join("package/a/one/Cargo.lock"), "merged lock\n").expect("lock");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(
        &work,
        &["commit", "--quiet", "--all", "-m", "merged, not pushed"],
    );
    // Borrow `&work`: lends the value without copying or giving it away.
    // Typed binding: `local: String`.
    let local: String = git(&work, &["rev-parse", "HEAD"]);
    return (root, work, pushed, local);
}

/// Delegated pick 1 (2026-11-03):
/// a local run compares with the upstream branch,
/// so a lockfile that arrived with a commit that is not on the upstream yet is new since the base.
/// The remembered pass is keyed by the commit.
#[test]
fn a_local_run_compares_with_the_upstream_branch_not_head() {
    let (_root, work, pushed, local) = repository_ahead_of_its_upstream();

    // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
    // Why:      Absence is a value the caller must check; there is no `null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Some(value) is  value
    // // None        is  undefined
    // ```
    // Borrow `&work`: lends the value without copying or giving it away.
    let base = resolve_trust_base(&work, false, None);

    // What:     `Ok(value)` and `Err(error)` build the two variants of `Result<T, E>`, Rust's success-or-failure value (siblings: `Option<T>`, a value or nothing; a TS function that throws has no value form of this).
    // Why:      Failure is returned as an ordinary value, so the caller must handle or forward it; nothing is thrown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Ok(value)  is  return value;
    // // Err(error) is  throw error;   (the caller sees it as a returned value)
    // ```
    // What:     `.clone()` makes an independent copy of an owned value (a new `String`, `Vec`, ...), leaving the original usable.
    // Why:      The copy can be stored or moved elsewhere while the original stays in place.
    // Gotcha:   Cloning a large value copies all of it; it is not free like passing a reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // structuredClone(value)  // or [...list] / {...object}
    // ```
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(base.commit, Ok(pushed.clone()));
    assert_ne!(pushed, local);
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(base.spelling, "@{upstream}");
}

/// CI keeps `HEAD`,
/// and an explicit `CARGO_SHADOW_TRUST_BASE` wins everywhere.
#[test]
fn ci_compares_with_head_and_an_explicit_base_wins() {
    let (_root, work, pushed, local) = repository_ahead_of_its_upstream();

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `None`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        resolve_trust_base(&work, true, None).commit,
        Ok(local.clone())
    );
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `Some`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        resolve_trust_base(&work, false, Some(&local)).commit,
        Ok(local)
    );
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `Some`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        resolve_trust_base(&work, true, Some(&pushed)).commit,
        Ok(pushed)
    );
}

/// Without an upstream the base falls back to the remote's default branch,
/// and without that to `HEAD`.
#[test]
fn without_an_upstream_the_base_is_origin_main_and_without_a_remote_it_is_head() {
    let (_root, work, pushed, local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["checkout", "--quiet", "-b", "feature"]);

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    let fallback = resolve_trust_base(&work, false, None);
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(fallback.commit, Ok(pushed));
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(fallback.spelling, "origin/main");

    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["remote", "remove", "origin"]);
    // `None`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    let alone = resolve_trust_base(&work, false, None);
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(alone.commit, Ok(local));
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(alone.spelling, "HEAD");
}

/// The reader names a commit and reads the lockfile there:
/// the text the base holds,
/// or the value that says it holds none there.
#[test]
fn the_reader_reads_a_lockfile_at_the_commit_and_an_absent_one_as_the_absent_value() {
    let (_root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    let read = git_lock_reader_at(&work, &pushed);

    let held: LockBaseRead = read("package/a/one");
    // `matches!`: says whether a value is one variant, and can bind that variant's parts for a further test.
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        matches!(&held, LockBaseRead::Text(text) if text.starts_with("pushed lock")),
        "the lockfile the base holds is not read as its own text: {held:?}"
    );
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(read("package/a/two"), LockBaseRead::Absent);
}

/// A repository whose catalog root sits below the top of the worktree:
/// the lockfile is at `catalog/package/a/one/Cargo.lock`,
/// one commit holds it,
/// and the folder the reader is pointed at is the `catalog` folder inside the work tree.
/// Returns the scratch folder,
/// the work tree and the commit.
fn repository_whose_catalog_is_below_the_top() -> (tempfile::TempDir, PathBuf, String) {
    let root = scratch();
    // Typed binding: `work: PathBuf`.
    let work: PathBuf = root.path().join("work");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::create_dir_all(work.join("catalog/package/a/one")).expect("work dir");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["init", "--quiet"]);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(
        work.join("catalog/package/a/one/Cargo.lock"),
        "catalog lock\n",
    )
    .expect("lock");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["add", "--", "catalog/package/a/one/Cargo.lock"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["commit", "--quiet", "-m", "catalog lock"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    // Typed binding: `commit: String`.
    let commit: String = git(&work, &["rev-parse", "HEAD"]);
    return (root, work, commit);
}

/// A catalog root below the top of the worktree:
/// `git show <commit>:<path>` reads its path from the top of the tree,
/// and `git ls-tree <commit> -- <path>` reads it from the folder the call runs in,
/// so the two calls must agree that the path is the catalog root's own.
/// The child reads the fixture with the system's own Git first on its search path,
/// and the outer half holds that the child passed.
#[test]
fn a_catalog_root_below_the_top_of_the_worktree_reads_the_lockfile_the_base_holds() {
    if is_the_child() {
        // What: `std::env::var(name)` reads one variable of this process as text.
        // Why: the outer half made the fixture and resolved its commit, and the child reads both from these two variables.
        let work: PathBuf =
            PathBuf::from(std::env::var(FIXTURE_FOLDER_VARIABLE).expect("the fixture folder"));
        let commit: String = std::env::var(BASE_COMMIT_VARIABLE).expect("the base commit");
        // Typed binding: `catalog: PathBuf`.
        let catalog: PathBuf = work.join("catalog");
        // Borrow `&catalog`: lends the value without copying or giving it away.
        let read = git_lock_reader_at(&catalog, &commit);
        let answer: LockBaseRead = read("package/a/one");
        // `matches!`: says whether a value is one variant, and can bind that variant's parts for a further test.
        // Macro `assert!`: builds or prints text (or a list) from a template.
        assert!(
            matches!(&answer, LockBaseRead::Text(text) if text.starts_with("catalog lock")),
            "a lockfile the base holds below the top of the worktree is not read as its own text: {answer:?}"
        );
        return;
    }
    let (root, work, commit) = repository_whose_catalog_is_below_the_top();
    // What: `program` is the link the child's search path finds under the name `git`.
    // Why: the system's own Git answers from the folder each call runs in, and the wrapper this host's search path names refuses a call from below the repository root.
    let program: PathBuf = root.path().join("git");
    std::os::unix::fs::symlink(SYSTEM_GIT, &program).expect("the system git's link");
    // What: `path` is the search path the child gets: the link's folder first, then the system's own folders.
    // Why: the reader starts `git` by name, so the first match is the system's own Git and the wrapper is never reached.
    let path: String = format!("{}:/usr/bin:/bin", root.path().display());
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the child reads the fixture with that search path, and a child that failed fails this half with its own words.
    let _heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            (FIXTURE_FOLDER_VARIABLE, work.to_str().expect("utf8")),
            (BASE_COMMIT_VARIABLE, commit.as_str()),
            ("PATH", path.as_str()),
        ],
    );
}

/// A repository whose crate is the catalog root:
/// `Cargo.toml` and `Cargo.lock` sit at the top of the work tree,
/// the first commit holds the manifest alone,
/// and the second holds the lockfile too.
/// Returns the scratch folder,
/// the work tree,
/// the commit before the lockfile and the commit that holds it.
/// Why:
/// The update hands the catalog root over as the empty crate dir
/// (`src/shadow_step.rs`,
/// `find_cargo_root` minus the catalog root's prefix),
/// so a control for that layout names the crate root as the empty text.
fn repository_whose_crate_is_the_catalog_root() -> (tempfile::TempDir, PathBuf, String, String) {
    let root = scratch();
    // Typed binding: `work: PathBuf`.
    let work: PathBuf = root.path().join("work");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::create_dir_all(&work).expect("work dir");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["init", "--quiet"]);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(
        work.join("Cargo.toml"),
        "[package]\nname = \"at-the-root\"\n",
    )
    .expect("manifest");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["add", "--", "Cargo.toml"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(
        &work,
        &["commit", "--quiet", "-m", "the crate, no lockfile yet"],
    );
    // Typed binding: `before: String`.
    let before: String = git(&work, &["rev-parse", "HEAD"]);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(work.join("Cargo.lock"), "version = 4\n").expect("lock");
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["add", "--", "Cargo.lock"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["commit", "--quiet", "-m", "the lockfile"]);
    // Typed binding: `with: String`.
    let with: String = git(&work, &["rev-parse", "HEAD"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    return (root, work, before, with);
}

/// A crate whose folder is the catalog root,
/// and a base commit that holds no lockfile:
/// the reader is pointed at the work tree's top and asked for the crate root there,
/// which is the empty text.
/// The base holds no lockfile for it,
/// so the answer is `Absent` and no line is printed.
/// The child does the read,
/// because the line would be written to the process's own standard error,
/// and the outer half reads what the child wrote there.
#[test]
fn a_crate_at_the_catalog_root_whose_base_holds_no_lockfile_is_read_as_absent() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child does the read and returns, and the outer half reads its standard error.
    if is_the_child() {
        // What: `std::env::var(name)` reads one variable of this process as text.
        // Why: the outer half made the fixture and resolved its base, and the child reads both from these two variables.
        let work: PathBuf =
            PathBuf::from(std::env::var(FIXTURE_FOLDER_VARIABLE).expect("the fixture folder"));
        let commit: String = std::env::var(BASE_COMMIT_VARIABLE).expect("the base commit");
        // Borrow `&work`: lends the value without copying or giving it away.
        let read = git_lock_reader_at(&work, &commit);
        // What: the empty text names the crate root itself, which is the work tree's top here.
        // Why: that is the crate dir the update hands over for this layout.
        let answer: LockBaseRead = read("");
        // Macro `assert_eq!`: builds or prints text (or a list) from a template.
        assert_eq!(
            answer,
            LockBaseRead::Absent,
            "a lockfile the base does not hold for the crate at the catalog root is not read as absent: {answer:?}"
        );
        return;
    }
    let (_root, work, before, _with) = repository_whose_crate_is_the_catalog_root();
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the child reads the fixture this half made, and a line about that read would be on the child's standard error.
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            (FIXTURE_FOLDER_VARIABLE, work.to_str().expect("utf8")),
            (BASE_COMMIT_VARIABLE, before.as_str()),
        ],
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !heard.contains("the lockfile of the verification base could not be read"),
        "a lockfile the base does not hold was reported as one that could not be read: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !heard.contains("not treated as absent"),
        "a lockfile the base does not hold was reported as one that is not an absence: {heard}"
    );
}

/// The same layout with the lockfile committed:
/// the reader is pointed at the work tree's top and asked for the crate root there,
/// and the base holds that lockfile,
/// so the answer is its own text.
/// This is the case the repair must not break.
#[test]
fn a_crate_at_the_catalog_root_reads_the_lockfile_its_base_holds() {
    let (_root, work, _before, with) = repository_whose_crate_is_the_catalog_root();
    // Borrow `&work`: lends the value without copying or giving it away.
    let read = git_lock_reader_at(&work, &with);
    // Borrow `&read`: lends the value without copying or giving it away.
    let answer: LockBaseRead = read("");
    // `matches!`: says whether a value is one variant, and can bind that variant's parts for a further test.
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        matches!(&answer, LockBaseRead::Text(text) if text.starts_with("version = 4")),
        "the lockfile the base holds for the crate at the catalog root is not read as its own text: {answer:?}"
    );
}

/// A crate whose folder is the catalog root is the repository's top itself,
/// and the reader built for that top finds the lockfile the base holds there
/// when it is asked for that crate root as `.`,
/// which is the name the repository-wide discovery gives it.
#[test]
fn a_crate_at_the_catalog_root_is_read_under_the_name_the_discovery_gives_it() {
    let (_root, work, _before, with) = repository_whose_crate_is_the_catalog_root();
    let read = git_lock_reader_at(&work, &with);

    let answer: LockBaseRead = read(CATALOG_ROOT_CRATE_DIR);

    assert!(
        matches!(&answer, LockBaseRead::Text(text) if text.starts_with("version = 4")),
        "the lockfile the base holds for the crate at the catalog root is not read as its own text: {answer:?}"
    );
}

/// The lockfile of a crate whose folder is the catalog root is spelled for `git` without a prefix,
/// so neither Git call names a path outside the repository,
/// while a crate below the top keeps its own folder in the path.
#[test]
fn the_lockfile_of_a_crate_at_the_catalog_root_is_spelled_for_git_without_a_prefix() {
    assert_eq!(
        super::lockfile_path_for_git(CATALOG_ROOT_CRATE_DIR),
        LOCKFILE_NAME
    );
    assert_eq!(super::lockfile_path_for_git(""), LOCKFILE_NAME);
    assert_eq!(
        super::lockfile_path_for_git("package/g/one"),
        "package/g/one/Cargo.lock"
    );
}

/// The variable that names the folder the stand-in `git` of the control below lives in,
/// for the child half of that control.
/// Why:
/// `git_lock_reader_at` starts `git` by name,
/// so the stand-in reaches it through the search path,
/// and the child half is the one that sets that path for itself.
const STAND_IN_FOLDER_VARIABLE: &str = "CARGO_SHADOW_GIT_BASE_STAND_IN_FOLDER";

/// The variable that names the fixture repository of the controls that read a real one in a child process,
/// and the one that names the commit it reads at.
/// Why:
/// The child half reads a real repository,
/// and the outer half made it,
/// so the two name it through the variables one process hands the other.
const FIXTURE_FOLDER_VARIABLE: &str = "CARGO_SHADOW_GIT_BASE_FIXTURE_FOLDER";
const BASE_COMMIT_VARIABLE: &str = "CARGO_SHADOW_GIT_BASE_COMMIT";

/// What:
/// A stand-in for a `git` that cannot read the object it is asked about,
/// and not a capture of any program:
/// every call it is given ends with status 128 and one line on standard error,
/// which is the shape of a read that did not answer.
/// Why:
/// The bound of a read is a wait of a minute,
/// so a read that fails at once is the only way to reach the other failures of that read in a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_GIT_THAT_CANNOT_READ_ITS_OBJECT_STORE = '#!/bin/sh\nprintf \'fatal: unable to read the object store of the stand-in\\n\' >&2\nexit 128\n';
/// ```
const A_STAND_IN_GIT_THAT_CANNOT_READ_ITS_OBJECT_STORE: &str =
    "#!/bin/sh\nprintf 'fatal: unable to read the object store of the stand-in\\n' >&2\nexit 128\n";

/// What:
/// A stand-in for a `git` whose `show` never answers and whose `ls-tree` answers that the base holds the path:
/// the shell replaces itself with a `sleep` of 30 seconds for `show`,
/// and prints one `ls-tree` line for every other call.
/// Why:
/// The stop of a `git show` is the branch this control pins,
/// and a program that answers its `show` cannot reach it;
/// the `ls-tree` behind that stop has to answer too,
/// or the control would pin the stop of the second call instead of the first.
/// The line's shape is the one `git ls-tree HEAD -- package/cargo-shadow/cli/Cargo.lock` printed on this host
/// with git 2.56.1 on 2026-12-11,
/// and its object name is made up:
/// the reader asks only whether that output is empty,
/// so no claim about a real Git's object name rests on this stand-in,
/// which is not a capture of any program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_GIT_THAT_NEVER_ANSWERS_SHOW_AND_HOLDS_THE_LOCKFILE =
///   '#!/bin/sh\nif [ "$1" = show ]; then\n  exec sleep 30\nfi\nprintf \'100644 blob 1111111111111111111111111111111111111111\\tpackage/a/one/Cargo.lock\\n\'\nexit 0\n';
/// ```
const A_STAND_IN_GIT_THAT_NEVER_ANSWERS_SHOW_AND_HOLDS_THE_LOCKFILE: &str = "#!/bin/sh\nif [ \"$1\" = show ]; then\n  exec sleep 30\nfi\nprintf '100644 blob 1111111111111111111111111111111111111111\tpackage/a/one/Cargo.lock\n'\nexit 0\n";

/// What:
/// A stand-in for a `git` that answers its `show` call and never answers its `ls-tree` one,
/// and not a capture of any program,
/// so no claim about a real Git rests on it:
/// `show` ends at once with status 128 and one line on standard error,
/// and every other call replaces itself with a `sleep` of 30 seconds.
/// Why:
/// The second call of the reader is reached only by a `git show` that did not answer,
/// so a control of that second call's stop has to answer the first call and stop the second;
/// one program that says which call it was given is how two different answers meet one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_GIT_THAT_ANSWERS_SHOW_AND_NEVER_ANSWERS_LS_TREE =
///   '#!/bin/sh\nif [ "$1" = show ]; then\n  printf \'fatal: unable to read the object store of the stand-in\\n\' >&2\n  exit 128\nfi\nexec sleep 30\n';
/// ```
const A_STAND_IN_GIT_THAT_ANSWERS_SHOW_AND_NEVER_ANSWERS_LS_TREE: &str = "#!/bin/sh\nif [ \"$1\" = show ]; then\n  printf 'fatal: unable to read the object store of the stand-in\\n' >&2\n  exit 128\nfi\nexec sleep 30\n";

/// What:
/// A stand-in for a `git` whose `show` keeps writing to its standard error for three seconds and then answers the lockfile,
/// and not a capture of any program:
/// the writes are the sign of work the reader must wait for,
/// and the lockfile's text is a made-up boundary value that only has to come back unchanged.
/// Why:
/// A call that is working is not ended at its quiet window,
/// and a stand-in that answers at once cannot tell a reader that waits for work from one that stops every call at its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_GIT_THAT_WORKS_LATE_THEN_ANSWERS = '#!/bin/sh\nif [ "$1" = show ]; then\n  i=0\n  while [ "$i" -lt 30 ]; do\n    printf x >&2\n    sleep 0.1\n    i=$((i+1))\n  done\n  printf lockfile\n  exit 0\nfi\nexit 1\n';
/// ```
const A_STAND_IN_GIT_THAT_WORKS_LATE_THEN_ANSWERS: &str = "#!/bin/sh\nif [ \"$1\" = show ]; then\n  i=0\n  while [ \"$i\" -lt 30 ]; do\n    printf x >&2\n    sleep 0.1\n    i=$((i+1))\n  done\n  printf lockfile\n  exit 0\nfi\nexit 1\n";

/// What:
/// The quiet window a control gives a stand-in that keeps writing for three seconds before it answers:
/// two seconds.
/// Why:
/// The call outlives its quiet window while it keeps showing work,
/// so a reader that ends it by the wall clock stops it,
/// and the two seconds leave the scope start of a loaded host room to settle.
const THE_QUIET_WINDOW_WHOSE_ANSWER_ARRIVES_AFTER_IT: Duration = Duration::from_secs(2);

/// Issue 6555:
/// a lockfile read that shows work must be waited for past its quiet window rather than stopped at a wall clock,
/// so a busy host does not turn a slow read into an unreadable base.
/// The child reads a stand-in `git` whose `show` writes for three seconds and then answers the lockfile,
/// under a quiet window of two seconds,
/// and the outer half holds that the child passed.
#[test]
fn a_lockfile_read_that_keeps_working_is_waited_for_past_its_quiet_window() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the reader starts `git` by name from PATH, which the outer half gives the child.
    if is_the_child() {
        let root: PathBuf =
            PathBuf::from(std::env::var(STAND_IN_FOLDER_VARIABLE).expect("the stand-in's folder"));
        // What: `git_lock_reader_within(root, commit, limit)` reads the lockfile under a quiet window this control names.
        // Why: two seconds is shorter than the stand-in's three seconds of work and short enough for a test.
        let read = git_lock_reader_within(
            &root,
            "the-base",
            THE_QUIET_WINDOW_WHOSE_ANSWER_ARRIVES_AFTER_IT,
        );
        let answer: LockBaseRead = read("package/a/one");
        // What: `LockBaseRead::Text("lockfile\n")` is the stand-in's answer with the newline the reader appends.
        // Why: a reader that ended the working call at its quiet window answers `Unreadable` instead.
        assert_eq!(
            answer,
            LockBaseRead::Text("lockfile\n".to_string()),
            "a lockfile read that kept showing work was not waited for past its quiet window: {answer:?}"
        );
        return;
    }
    let root = scratch();
    let program: PathBuf = root.path().join("git");
    std::fs::write(&program, A_STAND_IN_GIT_THAT_WORKS_LATE_THEN_ANSWERS).expect("stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    let path: String = format!(
        "{}:{}",
        root.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let _heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("utf8"),
            ),
        ],
    );
}

/// What:
/// The bound two controls give both Git calls of the reader:
/// 5 seconds.
/// Why:
/// One control needs its stand-in's `show` to answer before the second call can be asked at all,
/// and the other needs its stand-in's `ls-tree` to answer after a `show` that never answers,
/// and a bounded call whose start outlasts its bound ends before the program it started has begun.
/// That whole call of a stand-in that answers at once,
/// measured on this host on 2026-12-08 three times,
/// took 0.179 s,
/// 0.185 s and 0.225 s,
/// so 5 seconds leaves the answer room and is still far below the 60 seconds the shipped bound is.
const THE_BOUND_THAT_LETS_A_STAND_INS_CALL_ANSWER: Duration = Duration::from_secs(5);

/// What:
/// The quiet window a control gives a stand-in `git check-ignore` that writes for 800 ms before it answers:
/// 300 milliseconds.
/// Why:
/// The stand-in's work is longer than the window,
/// so a wall clock of that length would stop it while the progress watcher waits,
/// and the window is shorter than the stand-in's work for the same reason.
const THE_QUIET_WINDOW_OF_A_STAND_INS_READ: Duration = Duration::from_millis(300);

/// Issue 6555:
/// a lockfile the verification base could not be read for was read as an absent one there,
/// so every version in it counted as new since the base,
/// and the check refused a build whose own package had not changed.
/// The child reads a stand-in `git` whose `show` ends nonzero with a message and reaches no bound,
/// and the outer half reads what the run printed.
#[test]
fn a_base_lockfile_the_read_did_not_answer_for_is_not_read_as_an_absent_one() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child does the read and returns, and the outer half reads its standard error.
    if is_the_child() {
        // What: `std::env::var(name)` reads one variable of this process as text, and `expect` ends this control when it is absent.
        // Why: the outer half made the folder and its stand-in, and the child names both through this variable.
        let root: PathBuf =
            PathBuf::from(std::env::var(STAND_IN_FOLDER_VARIABLE).expect("the stand-in's folder"));
        // Borrow `&root`: lends the value without copying or giving it away.
        let read = git_lock_reader_at(&root, "the-base");
        let answer: LockBaseRead = read("package/a/one");
        // Macro `assert!`: builds or prints text (or a list) from a template.
        assert!(
            !matches!(answer, LockBaseRead::Absent),
            "a read that did not answer was read as an absent lockfile at the base: {answer:?}"
        );
        return;
    }
    let root = scratch();
    // What: `program` is the stand-in's own path inside the folder this control owns.
    // Why: the search path below names that folder, and the stand-in has to be reachable under the name `git`.
    let program: PathBuf = root.path().join("git");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(&program, A_STAND_IN_GIT_THAT_CANNOT_READ_ITS_OBJECT_STORE).expect("stand-in");
    // Borrow `&program`: lends the value without copying or giving it away.
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    // What: `path` is the search path the child gets: the stand-in's folder first, then this process's own list.
    // Why: the reader starts `git` by name, so the first match is the stand-in, and every other program the read starts still has to be found.
    let path: String = format!(
        "{}:{}",
        root.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the line is on the child's standard error, which this half cannot read from inside itself.
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("utf8"),
            ),
        ],
    );
    // What: `unreadable_line` is the head of the line the run printed for that read, built from the lead the crate itself prints.
    // Why: a line typed here in full could drift from the one the crate prints, and this control would then judge words nothing prints.
    let unreadable_line: String = format!(
        "{WARNING_LEAD}the lockfile of the verification base could not be read for `the-base:./package/a/one/Cargo.lock`"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains(&unreadable_line),
        "the run does not say that the base's lockfile could not be read: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("unable to read the object store of the stand-in"),
        "the line does not carry git's own words: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("not treated as absent"),
        "the line does not say that the lockfile is not an absent one: {heard}"
    );
}

/// What:
/// The answer a `git show` that ended at its bound leaves,
/// and the one line the run says about it:
/// the lockfile of the verification base could not be read,
/// so whether the base holds that lockfile is unknown,
/// and the lockfile is not treated as absent at the base.
/// Issue 6555's first answer read that stop as an absent lockfile at the base,
/// so every version in it was checked;
/// the owner chose the unreadable-file behavior for both stops on 2026-12-11
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
/// "Read the base lockfile only when Git can answer").
/// Why:
/// No control held the stop's new answer,
/// so a change of it would have been green while the README and the doc comments still described it.
/// The child reads a stand-in `git` that never answers its `show` and answers its `ls-tree` that the base holds the path,
/// under a bound long enough for that second call to answer,
/// and the outer half reads the line the run printed.
#[test]
fn a_show_that_ends_at_its_bound_answers_unreadable_and_says_so() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child does the read and returns, and the outer half reads its standard error.
    if is_the_child() {
        let root: PathBuf =
            PathBuf::from(std::env::var(STAND_IN_FOLDER_VARIABLE).expect("the stand-in's folder"));
        // What: `git_lock_reader_within(root, commit, limit)` is the reader under a bound this control names.
        // Why: the bound has to stop the `show` of this stand-in and still let the `ls-tree` behind it answer.
        let read = git_lock_reader_within(
            &root,
            "the-base",
            THE_BOUND_THAT_LETS_A_STAND_INS_CALL_ANSWER,
        );
        let answer: LockBaseRead = read("package/a/one");
        // Macro `assert_eq!`: builds or prints text (or a list) from a template.
        assert_eq!(
            answer,
            LockBaseRead::Unreadable,
            "a `git show` that ended at its bound is not read as a lockfile the base could not be read for: {answer:?}"
        );
        return;
    }
    let root = scratch();
    // What: `program` is the stand-in's own path inside the folder this control owns.
    // Why: the search path below names that folder, and the stand-in has to be reachable under the name `git`.
    let program: PathBuf = root.path().join("git");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(
        &program,
        A_STAND_IN_GIT_THAT_NEVER_ANSWERS_SHOW_AND_HOLDS_THE_LOCKFILE,
    )
    .expect("stand-in");
    // Borrow `&program`: lends the value without copying or giving it away.
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    // What: `path` is the search path the child gets: the stand-in's folder first, then this process's own list.
    // Why: the reader starts `git` by name, so the first match is the stand-in, and every other program the read starts still has to be found.
    let path: String = format!(
        "{}:{}",
        root.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the line is on the child's standard error, which this half cannot read from inside itself.
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("utf8"),
            ),
        ],
    );
    // What: `unreadable_line` is the head of the line the run printed for that read, built from the lead the crate itself prints.
    // Why: a line typed here in full could drift from the one the crate prints, and this control would then judge words nothing prints.
    let unreadable_line: String = format!(
        "{WARNING_LEAD}the lockfile of the verification base could not be read for `the-base:./package/a/one/Cargo.lock`"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains(&unreadable_line),
        "the run does not say that the base's lockfile could not be read: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    // What: the line has to name the `git show` that stopped,
    // and not the `git ls-tree` behind it, whose stop is another control's state.
    // Why: the two calls fail differently, and only the first one's stop is this control's subject.
    assert!(
        heard.contains("`git show the-base:./package/a/one/Cargo.lock`"),
        "the line does not name the `git show` that stopped: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("did not finish within"),
        "the line does not carry the stop's own words: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    // What: `the base holds that lockfile` is the answer of the `git ls-tree` the reader asked after the stopped `show`.
    // Why: it is what makes the whole read an unknown answer instead of an absence.
    assert!(
        heard.contains("the base holds that lockfile"),
        "the line does not say what the `git ls-tree` behind the stop answered: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("the lockfile is not treated as absent at the base"),
        "the line does not say that the lockfile is not an absent one: {heard}"
    );
    // What: `absent_sentence` is the part of the superseded line that said this stop is an absence and widens the check to every version.
    // Why: no line of this read may say it any more, and the new line's own words ("not treated as absent") do not contain it.
    let absent_sentence: &str =
        "the lockfile is treated as absent at the base, so every version in it is checked";
    // What: `printed_absent` says whether one line of the run begins with the crate's own warning lead and carries that sentence.
    // Why: the lead and the sentence both come from the code, and a line printed anywhere else would not be this answer.
    let printed_absent: bool = heard.lines().any(|line| {
        return line.starts_with(WARNING_LEAD) && line.contains(absent_sentence);
    });
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !printed_absent,
        "the run still says that the lockfile is treated as absent at the base: {heard}"
    );
}

/// What:
/// The answer a `git ls-tree` that ended at its bound leaves,
/// and what the run says about it:
/// the lockfile of the verification base could not be read,
/// so whether the base holds that lockfile is unknown,
/// and the lockfile is not treated as absent at the base.
/// Why:
/// No control held that answer either.
/// The child reads a stand-in `git` that answers `show` with status 128 and never answers `ls-tree`,
/// under a bound long enough for the first call to answer,
/// and the outer half reads the line the run printed.
#[test]
fn an_ls_tree_that_ends_at_its_bound_answers_unreadable_and_says_so() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child does the read and returns, and the outer half reads its standard error.
    if is_the_child() {
        let root: PathBuf =
            PathBuf::from(std::env::var(STAND_IN_FOLDER_VARIABLE).expect("the stand-in's folder"));
        // What: `git_lock_reader_within(root, commit, limit)` is the reader under a bound this control names.
        // Why: the bound has to outlast the `show` of this stand-in and still stop its `ls-tree` long before the shipped minute.
        let read = git_lock_reader_within(
            &root,
            "the-base",
            THE_BOUND_THAT_LETS_A_STAND_INS_CALL_ANSWER,
        );
        let answer: LockBaseRead = read("package/a/one");
        // Macro `assert_eq!`: builds or prints text (or a list) from a template.
        assert_eq!(
            answer,
            LockBaseRead::Unreadable,
            "a `git ls-tree` that ended at its bound is not read as an unreadable lockfile at the base: {answer:?}"
        );
        return;
    }
    let root = scratch();
    // What: `program` is the stand-in's own path inside the folder this control owns.
    // Why: the search path below names that folder, and the stand-in has to be reachable under the name `git`.
    let program: PathBuf = root.path().join("git");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(
        &program,
        A_STAND_IN_GIT_THAT_ANSWERS_SHOW_AND_NEVER_ANSWERS_LS_TREE,
    )
    .expect("stand-in");
    // Borrow `&program`: lends the value without copying or giving it away.
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    // What: `path` is the search path the child gets: the stand-in's folder first, then this process's own list.
    // Why: the reader starts `git` by name, so the first match is the stand-in, and every other program the read starts still has to be found.
    let path: String = format!(
        "{}:{}",
        root.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the line is on the child's standard error, which this half cannot read from inside itself.
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", path.as_str()),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("utf8"),
            ),
        ],
    );
    // What: `unreadable_line` is the head of the line the run printed for that read, built from the lead the crate itself prints.
    // Why: a line typed here in full could drift from the one the crate prints, and this control would then judge words nothing prints.
    let unreadable_line: String = format!(
        "{WARNING_LEAD}the lockfile of the verification base could not be read for `the-base:./package/a/one/Cargo.lock`"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains(&unreadable_line),
        "the run does not say that the base's lockfile could not be read: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("so whether the base holds that lockfile is unknown"),
        "the line does not say that the base's answer is unknown: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        heard.contains("the lockfile is not treated as absent at the base"),
        "the line does not say that the lockfile is not an absent one: {heard}"
    );
}

/// Issue 6555,
/// the other half of the pair the round above reads:
/// a lockfile the base does not hold is still an absent one and still leaves no line,
/// because a crate root the base has no lockfile for is not a failure.
/// The child reads a real repository at a commit that does not hold `package/a/two`,
/// and the outer half holds that the run printed nothing about that read.
#[test]
fn a_lockfile_the_base_does_not_hold_is_still_read_as_absent_and_leaves_no_line() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child does the read and returns, and the outer half reads its standard error.
    if is_the_child() {
        // What: `std::env::var(name)` reads one variable of this process as text.
        // Why: the outer half made the fixture and resolved its base, and the child reads both from these two variables.
        let work: PathBuf =
            PathBuf::from(std::env::var(FIXTURE_FOLDER_VARIABLE).expect("the fixture folder"));
        let commit: String = std::env::var(BASE_COMMIT_VARIABLE).expect("the base commit");
        // Borrow `&work`: lends the value without copying or giving it away.
        let read = git_lock_reader_at(&work, &commit);
        let answer: LockBaseRead = read("package/a/two");
        // Macro `assert_eq!`: builds or prints text (or a list) from a template.
        assert_eq!(
            answer,
            LockBaseRead::Absent,
            "a lockfile the base does not hold is not read as an absent one"
        );
        return;
    }
    let (_root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // What: `the_same_test_in_a_child(limit, environment)` runs this test again with the variables given and hands back what it wrote.
    // Why: the child reads the fixture this half made, and a line about that read would be on the child's standard error.
    let heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            (FIXTURE_FOLDER_VARIABLE, work.to_str().expect("utf8")),
            (BASE_COMMIT_VARIABLE, pushed.as_str()),
        ],
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !heard.contains("the lockfile of the verification base could not be read"),
        "a lockfile the base does not hold was reported as one that could not be read: {heard}"
    );
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        !heard.contains("not treated as absent"),
        "a lockfile the base does not hold was reported as one that is not an absence: {heard}"
    );
}

/// A base that names no commit is an error naming it,
/// not a panic.
#[test]
fn a_base_that_names_no_commit_is_an_error() {
    let (_root, work, _pushed, _local) = repository_ahead_of_its_upstream();

    // `Some`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    let base = resolve_trust_base(&work, false, Some("no-such-revision"));

    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        base.commit
            .expect_err("not a commit")
            .contains("no-such-revision")
    );
}

// Owner rules (2026-11-01, `package/git-policy/cli/SPEC.md`): "Invoke real git as rarely as possible." and "embed instead of
// spawning". The trust base is read from the repository's files; the tests count the Git processes a choice started and compare
// the answer with the system git as the oracle.

// Imports `crate::git_base::{TrustBase, resolve_trust_...`.
use crate::git_base::{
    TrustBase,
    resolve_trust_base_with,
};
// Imports `crate::git_refs::NativeEnvironment`.
use crate::git_refs::NativeEnvironment;

/// A disposable environment:
/// an empty home,
/// no system configuration,
/// no blocking variable.
fn isolated_environment(root: &Path) -> NativeEnvironment {
    // Typed binding: `home: PathBuf`.
    let home: PathBuf = root.join("home");
    // Borrow `&home`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::create_dir_all(&home).expect("home");
    // `Some`: the present or the absent value of an `Option`.
    return NativeEnvironment {
        home: Some(home),
        xdg_config_home: None,
        system_config: Some(root.join("no-system-config")),
        blocking_variable: None,
        git: crate::git_refs::GitProgram::default(),
        user_id: crate::git_refs::current_user_id(),
    };
}

fn oracle(
    work: &Path,
    revision: &str,
) -> String {
    // Borrow `&[`: lends the value without copying or giving it away.
    // Macro `format!`: builds or prints text (or a list) from a template.
    return git(
        work,
        &["rev-parse", "--verify", &format!("{revision}^{{commit}}")],
    );
}

fn chosen(
    root: &tempfile::TempDir,
    work: &Path,
    in_ci: bool,
) -> TrustBase {
    // `None`: the present or the absent value of an `Option`.
    // Borrow `&isolated_environment`: lends the value without copying or giving it away.
    return resolve_trust_base_with(work, in_ci, None, &isolated_environment(root.path()));
}

#[test]
fn a_plain_repository_is_answered_from_its_files_with_no_git_process() {
    let (root, work, pushed, local) = repository_ahead_of_its_upstream();

    // Borrow `&root`: lends the value without copying or giving it away.
    let local_run = chosen(&root, &work, false);
    // Borrow `&root`: lends the value without copying or giving it away.
    let ci_run = chosen(&root, &work, true);

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        (
            local_run.spelling.as_str(),
            local_run.commit.clone(),
            local_run.git_starts
        ),
        ("@{upstream}", Ok(pushed), 0)
    );
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        (
            ci_run.spelling.as_str(),
            ci_run.commit.clone(),
            ci_run.git_starts
        ),
        ("HEAD", Ok(local), 0)
    );
}

#[test]
fn packed_references_are_read_as_loose_ones_are() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["pack-refs", "--all", "--prune"]);

    // Borrow `&root`: lends the value without copying or giving it away.
    let base = chosen(&root, &work, false);

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!((base.commit.clone(), base.git_starts), (Ok(pushed), 0));
}

#[test]
fn without_an_upstream_the_fallbacks_are_read_from_the_files_too() {
    let (root, work, pushed, local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["checkout", "--quiet", "-b", "feature"]);
    // Borrow `&root`: lends the value without copying or giving it away.
    let from_origin = chosen(&root, &work, false);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["remote", "remove", "origin"]);
    // Borrow `&root`: lends the value without copying or giving it away.
    let alone = chosen(&root, &work, false);

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        (
            from_origin.spelling.as_str(),
            from_origin.commit.clone(),
            from_origin.git_starts
        ),
        ("origin/main", Ok(pushed), 0)
    );
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        (
            alone.spelling.as_str(),
            alone.commit.clone(),
            alone.git_starts
        ),
        ("HEAD", Ok(local), 0)
    );
}

#[test]
fn a_detached_head_has_no_upstream_and_is_its_own_base() {
    let (root, work, _pushed, local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["checkout", "--quiet", "--detach"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["remote", "remove", "origin"]);

    // Borrow `&root`: lends the value without copying or giving it away.
    let base = chosen(&root, &work, false);

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!((base.commit.clone(), base.git_starts), (Ok(local), 0));
}

#[test]
fn a_linked_worktree_reads_its_own_head_and_the_shared_configuration_and_references() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Typed binding: `linked: PathBuf`.
    let linked: PathBuf = root.path().join("linked");
    // Borrow `&work`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    git(
        &work,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked.to_str().expect("utf8"),
        ],
    );
    // Borrow `&linked`: lends the value without copying or giving it away.
    git(
        &linked,
        &["branch", "--quiet", "--set-upstream-to=origin/main"],
    );

    // Borrow `&root`: lends the value without copying or giving it away.
    let base = chosen(&root, &linked, false);

    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.clone()`: an independent owned copy.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        (base.spelling.as_str(), base.commit.clone(), base.git_starts),
        ("@{upstream}", Ok(pushed.clone()), 0)
    );
    // Borrow `&linked`: lends the value without copying or giving it away.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(oracle(&linked, "@{upstream}"), pushed);
}

/// Each layout or setting the reader cannot answer exactly costs one Git start,
/// and the answer is still Git's.
fn assert_asked_git(
    base: &TrustBase,
    expected: &str,
) {
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        base.git_starts >= 1,
        "the files should not have answered: {base:?}"
    );
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(base.commit, Ok(expected.to_string()));
}

#[test]
fn a_configuration_include_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(root.path().join("extra.config"), "[user]\n\tname = extra\n").expect("extra");
    // Borrow `&work`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    git(
        &work,
        &[
            "config",
            "include.path",
            root.path().join("extra.config").to_str().expect("utf8"),
        ],
    );

    // Borrow `&chosen`: lends the value without copying or giving it away.
    assert_asked_git(&chosen(&root, &work, false), &pushed);
}

#[test]
fn a_conditional_include_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(root.path().join("extra.config"), "[user]\n\tname = extra\n").expect("extra");
    // Borrow `&work`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    git(
        &work,
        &[
            "config",
            "includeIf.gitdir:/nowhere/.path",
            root.path().join("extra.config").to_str().expect("utf8"),
        ],
    );

    // Borrow `&chosen`: lends the value without copying or giving it away.
    assert_asked_git(&chosen(&root, &work, false), &pushed);
}

#[test]
fn an_include_in_the_users_configuration_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Typed binding: `environment: NativeEnvironment`.
    let environment: NativeEnvironment = isolated_environment(root.path());
    // `.clone()`: an independent owned copy.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    std::fs::write(
        environment.home.clone().expect("home").join(".gitconfig"),
        "[include]\n\tpath = /nowhere\n",
    )
    .expect("user config");

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&work`: lends the value without copying or giving it away.
    let base = resolve_trust_base_with(&work, false, None, &environment);

    // Borrow `&base`: lends the value without copying or giving it away.
    assert_asked_git(&base, &pushed);
}

#[test]
fn a_blocking_environment_variable_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // Typed binding: `environment: NativeEnvironment`.
    let mut environment: NativeEnvironment = isolated_environment(root.path());
    // `Some`: the present or the absent value of an `Option`.
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    environment.blocking_variable = Some("GIT_NAMESPACE".to_string());

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&resolve_trust_base_with`: lends the value without copying or giving it away.
    assert_asked_git(
        &resolve_trust_base_with(&work, false, None, &environment),
        &pushed,
    );
}

#[test]
fn a_worktree_specific_configuration_is_read_from_the_working_trees_own_file() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["config", "extensions.worktreeConfig", "true"]);
    // What: the working tree's own file names the branch's upstream, which the shared one does not.
    // Why: issue 6555 is about this file: Git reads it, so the reader reads it and starts no Git for the base.
    std::fs::write(
        work.join(".git/config.worktree"),
        "[branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n",
    )
    .expect("config.worktree");

    // Borrow `&chosen`: lends the value without copying or giving it away.
    let base = chosen(&root, &work, false);
    assert_eq!(
        (base.spelling.as_str(), base.commit, base.git_starts),
        ("@{upstream}", Ok(pushed), 0)
    );
}

#[test]
fn a_tag_that_shadows_the_remote_default_branch_is_asked_of_git() {
    let (root, work, _pushed, local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["checkout", "--quiet", "-b", "feature"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["tag", "origin/main", "HEAD"]);

    // `git rev-parse origin/main` prefers the tag, which is the local commit.
    assert_asked_git(&chosen(&root, &work, false), &local);
}

#[test]
fn a_negative_fetch_refspec_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(
        &work,
        &[
            "config",
            "--add",
            "remote.origin.fetch",
            "^refs/heads/nothing",
        ],
    );

    // Borrow `&chosen`: lends the value without copying or giving it away.
    assert_asked_git(&chosen(&root, &work, false), &pushed);
}

#[test]
fn a_symbolic_reference_where_a_commit_is_expected_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["checkout", "--quiet", "-b", "feature"]);
    // Borrow `&work`: lends the value without copying or giving it away.
    git(
        &work,
        &[
            "symbolic-ref",
            "refs/remotes/origin/main",
            "refs/remotes/origin/other",
        ],
    );
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["update-ref", "refs/remotes/origin/other", &pushed]);

    // Borrow `&chosen`: lends the value without copying or giving it away.
    assert_asked_git(&chosen(&root, &work, false), &pushed);
}

#[test]
fn the_reftable_reference_format_is_asked_of_git() {
    let (root, work, pushed, _local) = repository_ahead_of_its_upstream();
    // Borrow `&work`: lends the value without copying or giving it away.
    git(&work, &["config", "extensions.refStorage", "reftable"]);

    // The setting alone is what the reader refuses; the repository still has files, so Git (which ignores the setting while the
    // files exist) is not asked to read a reftable store here.
    let environment: NativeEnvironment = isolated_environment(root.path());
    // Borrow `&work`: lends the value without copying or giving it away.
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(crate::git_native::native_base(&work, false, &environment).is_err());
    // What:     `let _ = expr;` runs the expression and discards its result, including a failure.
    // Why:      The outcome does not matter here (a best-effort write or cleanup), and the compiler would otherwise warn about an unused `Result`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void expr;   // or try { expr } catch {}
    // ```
    let _ = pushed;
}

/// A caller may have a commit other than HEAD in hand,
/// as the frozen CI step does.
/// Require the native reader to prove it both loose and packed,
/// even with no Git program.
#[test]
fn an_explicit_commit_is_confirmed_from_its_contents_without_a_git_start() {
    let (root, work, pushed, local) = repository_ahead_of_its_upstream();
    let mut environment = isolated_environment(root.path());
    environment.git.program = root.path().join("no-git-here");
    assert_ne!(pushed, local);
    for packed in [false, true] {
        if packed {
            git(&work, &["gc", "--quiet"]);
            assert!(
                !work
                    .join(".git/objects")
                    .join(&pushed[..2])
                    .join(&pushed[2..])
                    .is_file()
            );
        }
        for spelling in [pushed.clone(), pushed.to_ascii_uppercase()] {
            let base = resolve_trust_base_with(&work, true, Some(&spelling), &environment);
            assert_eq!(base.spelling, spelling);
            assert_eq!(base.commit.as_deref(), Ok(pushed.as_str()), "{base:?}");
            assert_eq!(base.git_starts, 0, "packed={packed}, {base:?}");
        }
    }
}

/// Revision syntax,
/// abbreviated names and tags still need Git's interpretation.
/// A full object name does not alone prove the caller supplied a commit.
#[test]
fn an_explicit_revision_that_needs_git_keeps_one_verification_and_no_other_candidate() {
    let (root, work, pushed, local) = repository_ahead_of_its_upstream();
    let environment = isolated_environment(root.path());
    git(
        &work,
        &[
            "tag",
            "--annotate",
            "--message",
            "before",
            "before",
            &pushed,
        ],
    );
    let tag = git(&work, &["rev-parse", "refs/tags/before"]);
    assert_ne!(tag, pushed);
    for (spelling, expected) in [
        ("HEAD", &local),
        ("HEAD~", &pushed),
        (&pushed[..12], &pushed),
        (&tag, &pushed),
    ] {
        let base = resolve_trust_base_with(&work, false, Some(spelling), &environment);
        assert_eq!(base.commit.as_deref(), Ok(expected.as_str()), "{base:?}");
        assert_eq!(base.git_starts, 1, "{base:?}");
    }
    let blob = git(&work, &["rev-parse", "HEAD:package/a/one/Cargo.lock"]);
    for spelling in [blob, "0".repeat(pushed.len())] {
        let base = resolve_trust_base_with(&work, true, Some(&spelling), &environment);
        assert!(
            base.commit.is_err(),
            "an unconfirmed object cannot select HEAD: {base:?}"
        );
        assert_eq!(base.git_starts, 1, "{base:?}");
    }
}

/// Issue 6555,
/// the work item the page words "give the silent stops a voice":
/// a `git check-ignore` that ran past its bound used to leave no line at all,
/// so a run said nothing about the crate whose answer came from a question Git never answered.
/// The child asks the question of a program that never answers under a bound of 50 ms,
/// and the outer half reads what it printed.
#[test]
fn a_check_ignore_that_passes_its_bound_says_what_was_stopped_and_for_which_path() {
    // What: `is_the_child()` says whether this is the half the outer one started.
    // Why: the child asks the question and returns, and the outer half reads its standard error.
    if is_the_child() {
        let root = scratch();
        // What: `program` is an executable stand-in that replaces itself with a `sleep`, so the kill ends the program and nothing it started.
        // Why: this stands in for a Git that never answers, which is the only way to reach the bound in a test.
        let program: PathBuf = root.path().join("a-git-that-never-answers");
        // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
        std::fs::write(&program, "#!/bin/sh\nexec sleep 30\n").expect("stand-in");
        // Borrow `&program`: lends the value without copying or giving it away.
        std::fs::set_permissions(
            &program,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("executable");
        // What: `is_git_ignored_with(root, relative, program, limit)` asks the named program whether the path is ignored, within that bound.
        // Why: 50 ms is far below what a script needs, so the stop is the branch this test is about.
        let ignored = crate::git_base::is_git_ignored_with(
            root.path(),
            "crate-dir",
            &program,
            Duration::from_millis(50),
        );
        assert!(
            !ignored,
            "a question that never answered is not a clear `ignored` answer"
        );
        return;
    }
    // What: `the_same_test_in_a_child(...)` runs this test again and hands back what it wrote.
    // Why: the line is on the child's standard error, which this half cannot read from inside itself.
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    assert!(
        heard.contains("`git check-ignore --quiet -- \"crate-dir\"`"),
        "the line does not name the call and the path it was stopped for: {heard}"
    );
    assert!(
        heard.contains("did not finish within 50ms"),
        "the line does not say after how long it was stopped: {heard}"
    );
    assert!(
        heard.contains(
            "The crate is treated as not ignored, so every version locked in it is checked against the catalog policy"
        ),
        "the line does not say what the command did instead: {heard}"
    );
}

/// What:
/// A `git check-ignore` that keeps showing work past its quiet window is waited for and its exit status is the answer,
/// and a stand-in program that answers thus is not a capture of any program.
/// Why:
/// The `check-ignore` call shares the Git quiet window (issue 6555),
/// and a wall clock of 300 ms would end a program that wrote for 800 ms before it answered 0.
#[test]
fn a_check_ignore_that_keeps_working_is_waited_for_past_its_quiet_window() {
    let root = scratch();
    let program: PathBuf = root.path().join("working-git");
    std::fs::write(
        &program,
        "#!/bin/sh\ni=0\nwhile [ \"$i\" -lt 8 ]; do\n  printf x >&2\n  sleep 0.1\n  i=$((i+1))\ndone\nexit 0\n",
    )
    .expect("stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("executable");
    let ignored: bool = crate::git_base::is_git_ignored_with(
        root.path(),
        "crate-dir",
        &program,
        THE_QUIET_WINDOW_OF_A_STAND_INS_READ,
    );
    assert!(
        ignored,
        "a check-ignore that kept showing work was not waited for past its quiet window"
    );
}

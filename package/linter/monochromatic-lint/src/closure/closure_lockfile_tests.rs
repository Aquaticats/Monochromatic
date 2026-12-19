//! What:
//!  Controls of the lockfile a git answer is measured against.
//! Why:
//!  A misread lockfile turns the gap a fetch fills into a failure and back,
//!  so the file's own line grammar and the walk that finds it are held by tests,
//!  each against the line cargo wrote in this round's capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a git source line pins a revision', () => { expect(pinsGitSource(lock, url)).toBe(true); });
//! ```

use super::{
    lockfile_at_or_above,
    pins_git_source,
    without_fragment,
};
use crate::test_fs::Fixture;
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// The url cargo printed in the answer this round captured
/// (`doc/cargo-offline-failure-answers-2026-11-28/git-rev-bumped-cold.stderr`),
///  shortened to the file path it names at its own folder,
///  under the test's fixture home.
fn answered_url(home: &Path) -> String {
    return format!("file://{}/gitdep?rev={ANSWERED_REVISION}", home.display());
}

/// The revision that url asks for,
/// which is what a lockfile writes after the `#`.
const ANSWERED_REVISION: &str = "6ad075a549eb53d46de9f85265877a93c7a121fb";

/// The lockfile line cargo writes for that source,
///  copied from this repository's own lockfile
///  (`package/terminal/app/Cargo.lock`,
///  the `portable-pty` entry,
///  `source = "git+https://github.com/wezterm/wezterm?rev=f78f72...#f78f72..."`),
///  with the url and revision this round's answer names.
fn pinned_lock(url: &str) -> String {
    return format!(
        "[[package]]\nname = \"gdep\"\nversion = \"0.1.0\"\nsource = \"git+{url}#{ANSWERED_REVISION}\"\n"
    );
}

/// A lockfile that pins the answered revision answers yes for the answered url.
#[test]
fn a_lockfile_that_pins_the_revision_answers_yes() {
    let fixture: Fixture = Fixture::new();
    let url: String = answered_url(fixture.path.as_path());
    assert!(pins_git_source(
        pinned_lock(url.as_str()).as_str(),
        url.as_str()
    ));
}

/// A lockfile that pins another revision of the same source answers no,
///  which is the repository's own shape when a `rev` moves in `Cargo.toml` alone.
#[test]
fn a_lockfile_that_pins_another_revision_answers_no() {
    let fixture: Fixture = Fixture::new();
    let url: String = answered_url(fixture.path.as_path());
    let other: String = String::from("0".repeat(ANSWERED_REVISION.len()));
    assert!(!pins_git_source(
        pinned_lock(url.as_str()).as_str(),
        format!("{url}#")
            .replace(ANSWERED_REVISION, other.as_str())
            .as_str()
    ));
}

/// A lockfile that names the source and pins nothing answers no.
#[test]
fn a_lockfile_that_pins_no_revision_answers_no() {
    let fixture: Fixture = Fixture::new();
    let url: String = answered_url(fixture.path.as_path());
    let line: String = format!("source = \"git+{url}\"\n");
    assert!(!pins_git_source(line.as_str(), url.as_str()));
}

/// A source whose path continues past the answered url answers no,
///  so a neighbour's lockfile never stands in for this one.
#[test]
fn a_source_that_only_starts_with_the_url_answers_no() {
    let fixture: Fixture = Fixture::new();
    let url: String = answered_url(fixture.path.as_path());
    let line: String = format!("source = \"git+{url}2#{ANSWERED_REVISION}\"\n");
    assert!(!pins_git_source(line.as_str(), url.as_str()));
}

/// The url without the fragment cargo appends when it already knows the commit,
///  which is how one answer and the lockfile's line are compared.
#[test]
fn a_fragment_is_dropped_and_a_url_without_one_is_kept() {
    assert_eq!(
        without_fragment("file:///g?rev=6ad0#6ad0"),
        "file:///g?rev=6ad0"
    );
    assert_eq!(
        without_fragment("file:///g?branch=side"),
        "file:///g?branch=side"
    );
}

/// The nearest lockfile at or above a package is the one asked about,
///  and a package with none above it answers nothing.
#[test]
fn the_lockfile_found_is_the_nearest_one_above_the_package() {
    let fixture: Fixture = Fixture::new();
    let member: PathBuf = fixture.path.join("app").join("src");
    fs::create_dir_all(&member).expect("the member directory is created");
    assert!(
        lockfile_at_or_above(member.as_path()).is_none(),
        "a package with no lockfile above it has none"
    );
    let root_lock: PathBuf = fixture.path.join("Cargo.lock");
    fs::write(&root_lock, "version = 4\n").expect("the workspace lockfile is written");
    assert_eq!(
        lockfile_at_or_above(member.as_path()),
        Some(root_lock),
        "the workspace root's lockfile is the one a member is resolved with"
    );
    let package: PathBuf = fixture.path.join("app");
    let own_lock: PathBuf = package.join("Cargo.lock");
    fs::write(&own_lock, "version = 4\n").expect("the package lockfile is written");
    assert_eq!(
        lockfile_at_or_above(package.as_path()),
        Some(own_lock),
        "a package that holds its own lockfile is measured against that one"
    );
}

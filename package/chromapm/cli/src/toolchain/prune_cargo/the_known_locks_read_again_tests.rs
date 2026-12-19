//! Unit tests of the two lines the read taken again before a deletion says:
//! the one about a version a known lock names now,
//! and the one about a version a lock this run cannot read keeps.
//! Each line's words are held as their exact text,
//! because a person acts on them:
//! the first names the lock that keeps the version,
//! and the second names the lock whose words the next run prints.

/// Imports the owned path type the fixture returns.
use std::path::PathBuf;

/// Imports the two lines themselves.
use super::the_known_locks_read_again::{
    the_line_about_a_lock_this_run_cannot_read,
    the_line_about_a_version_a_lock_names_now,
};
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// What:
/// `fixture_paths` is a kept version's directory and the lock whose row names it,
/// both under a disposable fixture home.
/// Why:
/// The line's exact text is the assertion,
/// so the two paths it names are built once in a fixture home the test makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixturePaths = () => { const root = scratch(); const home = join(root, 'home'); return [home, join(home, '.local/share/monochromatic-dev/toolchain/fd-find/1.1.0'), join(home, 'work/chromapm.lock.json')]; };
/// ```
fn fixture_paths() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let root = scratch();
    let home = root.path().join("home");
    return (
        root,
        home.join(".local/share/monochromatic-dev/toolchain/fd-find/1.1.0"),
        home.join("work/chromapm.lock.json"),
    );
}

#[test]
fn the_line_about_a_version_a_lock_names_now_names_the_version_and_the_lock() {
    // What: the line as this build writes it, which is the whole of what the test holds.
    // Why: a person reading it learns which version stayed and which lock asked for it, and nothing else is claimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLineAboutAVersionALockNamesNow(THE_VERSION, THE_LOCK)).toBe('chromapm: kept ...');
    // ```
    let (_root, version, lock) = fixture_paths();
    assert_eq!(
        the_line_about_a_version_a_lock_names_now(&version, &lock),
        format!(
            "chromapm: kept {}: the known lock {} names this version now, and no lock named it when this run planned the deletions, so a version a lock names by then stays",
            version.display(),
            lock.display()
        )
    );
}

#[test]
fn the_line_about_a_lock_this_run_cannot_read_names_the_version_the_lock_and_where_the_words_are() {
    // What: the line as this build writes it, naming the version, the lock, and the run that says what is wrong.
    // Why: the words about that lock are the first read's to say, so this line points at the run that prints them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLineAboutALockThisRunCannotRead(THE_VERSION, THE_LOCK)).toBe('chromapm: kept ...');
    // ```
    let (_root, version, lock) = fixture_paths();
    assert_eq!(
        the_line_about_a_lock_this_run_cannot_read(&version, &lock),
        format!(
            "chromapm: kept {}: the known lock {} could not be read again before this deletion, and a lock that cannot be read keeps the version it may name; the next run reads that lock first and says what is wrong with it",
            version.display(),
            lock.display()
        )
    );
}

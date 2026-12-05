//! Unit tests of the two lines the read taken again before a deletion says:
//! the one about a version a known lock names now,
//! and the one about a version a lock this run cannot read keeps.
//! Each line's words are held as their exact text,
//! because a person acts on them:
//! the first names the lock that keeps the version,
//! and the second names the lock whose words the next run prints.

/// Imports the borrowed path type the lines are written about.
use std::path::Path;

/// Imports the two lines themselves.
use super::the_known_locks_read_again::{
    the_line_about_a_lock_this_run_cannot_read,
    the_line_about_a_version_a_lock_names_now,
};

/// What:
/// The directory a kept version stands at,
/// spelled as one line of a test anyway.
/// Why:
/// The line's exact text is the assertion,
/// so the two paths it names are fixed here and not built from a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VERSION: string = '/home/a/.local/share/monochromatic-dev/toolchain/fd-find/1.1.0';
/// ```
const THE_VERSION: &str = "/home/a/.local/share/monochromatic-dev/toolchain/fd-find/1.1.0";

/// What:
/// The lock whose row keeps that version,
/// or that could not be read.
/// Why:
/// Both lines name it,
/// and a person reads which file to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LOCK: string = '/home/a/work/toolchain.lock.json';
/// ```
const THE_LOCK: &str = "/home/a/work/toolchain.lock.json";

#[test]
fn the_line_about_a_version_a_lock_names_now_names_the_version_and_the_lock() {
    // What: the line as this build writes it, which is the whole of what the test holds.
    // Why: a person reading it learns which version stayed and which lock asked for it, and nothing else is claimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLineAboutAVersionALockNamesNow(THE_VERSION, THE_LOCK)).toBe('mpm-shadow: kept ...');
    // ```
    assert_eq!(
        the_line_about_a_version_a_lock_names_now(Path::new(THE_VERSION), Path::new(THE_LOCK)),
        "mpm-shadow: kept /home/a/.local/share/monochromatic-dev/toolchain/fd-find/1.1.0: the known lock \
         /home/a/work/toolchain.lock.json names this version now, and no lock named it when this run planned the \
         deletions, so a version a lock names by then stays"
    );
}

#[test]
fn the_line_about_a_lock_this_run_cannot_read_names_the_version_the_lock_and_where_the_words_are() {
    // What: the line as this build writes it, naming the version, the lock, and the run that says what is wrong.
    // Why: the words about that lock are the first read's to say, so this line points at the run that prints them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLineAboutALockThisRunCannotRead(THE_VERSION, THE_LOCK)).toBe('mpm-shadow: kept ...');
    // ```
    assert_eq!(
        the_line_about_a_lock_this_run_cannot_read(Path::new(THE_VERSION), Path::new(THE_LOCK)),
        "mpm-shadow: kept /home/a/.local/share/monochromatic-dev/toolchain/fd-find/1.1.0: the known lock \
         /home/a/work/toolchain.lock.json could not be read again before this deletion, and a lock that cannot be \
         read keeps the version it may name; the next run reads that lock first and says what is wrong with it"
    );
}

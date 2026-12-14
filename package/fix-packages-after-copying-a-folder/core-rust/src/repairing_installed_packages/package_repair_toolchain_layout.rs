//! What:
//!  Which of the two toolchain layouts a worktree holds:
//!  the lock files it keeps,
//!  the name this repair reads as its toolchain lock,
//!  the program that installs from that lock,
//!  the other program it falls back to,
//!  and where the worktree keeps its own link to each program.
//! Why:
//!  A checkout made before the rename of `mpm-shadow` to `chromapm` keeps
//!  `toolchain.lock.json` and installs it with `mpm-shadow`,
//!  and a checkout made after the rename keeps `chromapm.lock.json` and installs it with `chromapm`.
//!  An old worktree and a new one are both live at once,
//!  and a worktree is never migrated by moving its directory:
//!  the lock the worktree holds is what says which layout it is in,
//!  so the repair asks the worktree instead of assuming one name.
//!  `package_repair_toolchain.rs` would otherwise pass the file-size limit,
//!  and four files of this module ask the same question,
//!  so it lives in a file of its own that reads nothing of theirs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const lockFilesOf = (destination: string) => [...];
//! export const programsOf = (destination: string) => ['chromapm', 'mpm-shadow'];
//! ```

/// Import the two lock names and the order a worktree is asked about them in.
use super::names_and_bounds::{
    CHROMAPM_LOCK_FILE,
    CHROMAPM_PROGRAM,
    EARLIER_LOCK_FILE,
    EARLIER_PROGRAM,
    LOCK_FILES,
    TOOLCHAIN_BIN,
};
/// Import the borrowed filesystem path a worktree is,
/// whose owned sibling is `PathBuf`.
/// Why:
///  Every question below names a worktree and reads nothing else.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The lock files the worktree at `destination` holds,
///  this release's name first,
///  or both names when it holds neither.
/// Why:
///  A record that names any lock this worktree holds names this worktree,
///  so the comparison must know every name it may have,
///  and a worktree with a new lock and an old one left from a half-finished rename holds both:
///  a record written by either program is that worktree's own.
///  A worktree that holds neither is answered with both names,
///  because a record naming the lock the worktree expects is not a copy of another checkout's,
///  which is the answer the repair gave before these names were asked at all.
///  The name is looked up, not read, so a lock behind a link of the person's own counts as held:
///  that is the lock the worktree means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockFilesOf(destination: string): readonly string[] {
///   const held = ['chromapm.lock.json', 'toolchain.lock.json'].filter((name) => existsSync(join(destination, name)));
///   return held.length > 0 ? held : ['chromapm.lock.json', 'toolchain.lock.json'];
/// }
/// ```
pub(super) fn lock_files_of(destination: &Path) -> Vec<&'static str> {
    // What: `Vec::new` is an empty growable list, whose fixed-length sibling is an array `[T; N]`.
    // Why: the names the worktree holds are found one at a time, and how many there are is not known before the loop.
    // In TS: `const held: string[] = []`
    let mut held: Vec<&'static str> = Vec::new();
    for name in LOCK_FILES {
        // What: `metadata()` asks `stat(2)` about the name and follows a link, and `is_ok()` says the name answered.
        // Why: a name that answers is a lock the worktree holds, whether or not this repair can read it as one.
        // In TS: `if (existsSync(join(destination, name)))`
        if destination.join(name).metadata().is_ok() {
            // What: `*name` reads the borrowed name out of the list to push it into `held`, and the pushed value is
            //  the same `&'static str` rather than a copy of its bytes.
            // Why: the caller answers with names that outlive the list this function builds.
            // In TS: `held.push(name)`
            held.push(*name);
        }
    }
    if held.is_empty() {
        // What: `to_vec()` builds a new growable list holding the same borrowed names.
        // Why: the caller owns the list it walks, and a worktree holding neither lock still has both names to compare.
        // In TS: `return ['chromapm.lock.json', 'toolchain.lock.json']`
        return LOCK_FILES.to_vec();
    }
    // What: the tail expression answers the names the worktree holds, and no trailing `;` makes it the return value.
    // Why: every reader of this file asks which names the worktree may have named.
    // In TS: `return held;`
    return held;
}

/// What:
///  Whether the worktree at `destination` is in this release's layout,
///  which a worktree holding neither lock also answers yes.
/// Why:
///  The program to run and the task a person is told to run both follow the layout,
///  and a worktree that holds no lock at all has nothing older than this release to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsTheNewestLock = (destination: string) => lockFilesOf(destination)[0] === 'chromapm.lock.json';
/// ```
pub(crate) fn holds_the_newest_lock(destination: &Path) -> bool {
    // What: `first()` borrows the list's first name, `Some(&NAME)` is the present variant of `Option` holding the same
    //  borrow, and `==` compares the two options: a list whose first name is this release's answers equal. The `return`
    //  makes this the function's answer.
    // Why:  the list is never empty, and the answer is about the first name alone, so one comparison states it without
    //  a closure of its own.
    // In TS: `return lockFilesOf(destination)[0] === CHROMAPM_LOCK_FILE`
    return lock_files_of(destination).first() == Some(&CHROMAPM_LOCK_FILE);
}

/// What:
///  The name this repair reads as the worktree's toolchain lock.
/// Why:
///  The removal's diagnostic line names the lock whose launcher names it looked for,
///  and a person reading it must know which file the repair read,
///  which in an old worktree is not this release's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLockFileOf = (destination: string) => holdsTheNewestLock(destination) ? 'chromapm.lock.json' : 'toolchain.lock.json';
/// ```
pub(super) fn the_lock_file_of(destination: &Path) -> &'static str {
    if holds_the_newest_lock(destination) {
        return CHROMAPM_LOCK_FILE;
    }
    // What: the tail expression answers the old layout's name.
    // Why: this worktree keeps a lock older than the rename, so that is the file a person has to look at.
    // In TS: `return EARLIER_LOCK_FILE;`
    return EARLIER_LOCK_FILE;
}

/// What:
///  The program the worktree's own layout needs,
///  which is the program that wrote its lock.
/// Why:
///  The message for a worktree whose program is not installed names one program,
///  and naming the wrong one sends a person to install something the worktree's lock still would not be read by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectedProgramOf = (destination: string) => holdsTheNewestLock(destination) ? 'chromapm' : 'mpm-shadow';
/// ```
pub(super) fn expected_program_of(destination: &Path) -> &'static str {
    if holds_the_newest_lock(destination) {
        return CHROMAPM_PROGRAM;
    }
    // What: the tail expression answers the older layout's program.
    // Why: a worktree keeping `toolchain.lock.json` is installed by the program that understands that file.
    // In TS: `return EARLIER_PROGRAM;`
    return EARLIER_PROGRAM;
}

/// What:
///  The programs to try,
///  in the order to try them:
///  the one the worktree's own layout needs,
///  then the other.
/// Why:
///  The first one is the program that reads the lock the worktree holds,
///  and picking the other first would hand a new lock to a program that cannot read it;
///  the second is still tried,
///  because a worktree renamed before its program was installed is repaired by whichever program is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programsOf = (destination: string) => holdsTheNewestLock(destination) ? ['chromapm', 'mpm-shadow'] : ['mpm-shadow', 'chromapm'];
/// ```
pub(super) fn programs_of(destination: &Path) -> Vec<&'static str> {
    if holds_the_newest_lock(destination) {
        // What: `vec![a, b]` builds a two-entry growable list holding the borrowed names.
        // Why: the caller walks the programs it may start, and the count is the layout's answer.
        // In TS: `return ['chromapm', 'mpm-shadow']`
        return vec![CHROMAPM_PROGRAM, EARLIER_PROGRAM];
    }
    // What: the tail expression answers the older layout's program first, then this release's.
    // Why: the worktree's lock is read by the first program, and the second is only a fallback.
    // In TS: `return ['mpm-shadow', 'chromapm'];`
    return vec![EARLIER_PROGRAM, CHROMAPM_PROGRAM];
}

/// What:
///  Where a worktree keeps its own link to `program`,
///  as a path relative to the worktree.
/// Why:
///  A search path that provides no program leaves the worktree's own link,
///  and both programs sit in the one directory this repository has always exposed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownLinkOf = (program: string) => join('.cache/toolchain-bin', program);
/// ```
pub(super) fn own_link_of(program: &str) -> PathBuf {
    // What: `Path::new` borrows a path made from a string, and `join` appends the program's name to it.
    // Why: the caller joins the result onto the worktree, so the link's place is stated once here.
    // In TS: `return join('.cache/toolchain-bin', program)`
    return Path::new(TOOLCHAIN_BIN).join(program);
}

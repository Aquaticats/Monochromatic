//! What:
//! Lists every `Cargo.lock` path a base revision holds,
//! so a comparison trusts versions held by any lock at that revision.
//! Why:
//! The decision trusts every version some `Cargo.lock` held at the base,
//! so checking one named folder must still read the lockfiles of every other folder there.
//! One `git ls-tree -r` lists all of them relative to the catalog root;
//! the batch reader then reads their blobs together.

/// What:
/// `use std::path::Path;` imports the borrowed path type,
/// a view into an owned path string (sibling:
/// `PathBuf`,
/// which owns its text).
/// Why:
/// The catalog root is lent to the Git command without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one type for this: string
/// ```
use std::path::Path;
/// What:
/// `use std::process::Command;` imports the process builder.
/// Why:
/// It describes the one `git ls-tree` call that lists the base revision's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// What:
/// `use std::time::Duration;` imports a length of time.
/// Why:
/// The Git call is given the quiet window its caller set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one type for this: number
/// ```
use std::time::Duration;

/// What:
/// `use crate::bounded_run::{Bound, rerun_text};` imports the deadline record and the rerun command text.
/// Why:
/// The listing waits no longer than the shared ceiling and reports how to run it again on a stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, rerunText } from './bounded-run.ts';
/// ```
use crate::bounded_run::{
    Bound,
    rerun_text,
};
/// What:
/// `use crate::bounded_run_progress::output_within_until_no_sign_of_work;` imports the run that ends a silent child only on its quiet window or ceiling.
/// Why:
/// The listing uses the same bounded Git read as every other base read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithinUntilNoSignOfWork } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::output_within_until_no_sign_of_work;
/// What:
/// `use crate::constants::{CATALOG_ROOT_CRATE_DIR, LOCKFILE_NAME, WARNING_LEAD};` imports three names.
/// They are the catalog-root spelling,
/// the lockfile file name and the warning prefix.
/// Why:
/// The parsed paths become crate-root spellings and a failure prints one warning line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CATALOG_ROOT_CRATE_DIR, LOCKFILE_NAME, WARNING_LEAD } from './constants.ts';
/// ```
use crate::constants::{
    CATALOG_ROOT_CRATE_DIR,
    LOCKFILE_NAME,
    WARNING_LEAD,
};

/// What:
/// `use super::{how_it_ended, last_line_of};` imports the shared spellings of a child's ending and its last error line.
/// Why:
/// A failed listing prints the same status and last message as the other Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { howItEnded, lastLineOf } from './git-base.ts';
/// ```
use super::{
    how_it_ended,
    last_line_of,
};

/// What:
/// `pub(super) fn all_lockfile_roots_at(root, commit, limit) -> Result<Vec<String>, String>` runs one
/// `git ls-tree -r --name-only -z <commit>` in `root` and turns every `Cargo.lock` path it prints into its crate root.
/// Why:
/// A base revision's trusted versions are the union over every lockfile it holds,
/// so the comparison needs every crate root there.
/// A caller's named folders do not narrow that union.
/// The paths are relative to `root`,
/// the catalog root,
/// so the root's own `Cargo.lock` becomes `.` and `folder/Cargo.lock` becomes `folder`.
/// A failed or stopped listing answers the error naming the commit and prints the warning line beside it,
/// so no version is checked against a base that was only partly listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allLockfileRootsAt(root: string, commit: string, limit: number): string[]
/// ```
pub(super) fn all_lockfile_roots_at(
    root: &Path,
    commit: &str,
    limit: Duration,
) -> Result<Vec<String>, String> {
    // What: `Command::new("git")` is one Git process; `.args(...)` gives it the listing words and `.current_dir(root)` chooses the catalog root.
    // Why: running in the catalog root makes `git ls-tree` print paths relative to it, the same spelling the batch reader requests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn('git', ['ls-tree', '-r', '--name-only', '-z', commit], { cwd: root });
    // ```
    let mut command: Command = Command::new("git");
    command
        .args(["ls-tree", "-r", "--name-only", "-z", commit])
        .current_dir(root);
    // What: `what` is the command line and purpose shown in a stop's message.
    // Why: a stop names exactly which Git call did not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const what = `\`git ls-tree -r --name-only -z ${commit}\` (cargo-shadow lists the lockfiles of the verification base)`;
    // ```
    let what: String = format!(
        "`git ls-tree -r --name-only -z {commit}` (cargo-shadow lists the lockfiles of the verification base)"
    );
    // What: `bound` is the ceiling and rerun text of this Git call.
    // Why: nothing waits forever, and a stop reports how to ask again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit: GIT_CALL_CEILING_SECONDS, what, rerun: rerunText() };
    // ```
    let bound: Bound = Bound {
        limit: Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
        what: what.clone(),
        rerun: rerun_text(),
    };
    // What: `listed` is the successful output; a failure or stop returns the listing failure before any root is returned.
    // Why: a partial listing would silently drop some base lockfiles and check their held versions again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = outputWithinUntilNoSignOfWork(command, undefined, bound, limit);
    // if (!listed.ok) throw new Error(listingFailure(commit, listed.detail));
    // ```
    let listed = match output_within_until_no_sign_of_work(&mut command, None, &bound, limit) {
        Ok(done) if done.status.success() => done,
        Ok(done) => {
            let failure: String = format!(
                "{what} ended with {} and said `{}`",
                how_it_ended(&done.status),
                last_line_of(&done.stderr)
            );
            return Err(listing_failure(commit, &failure));
        }
        Err(error) => return Err(listing_failure(commit, &error.to_string())),
    };
    // What: `names` is the NUL-separated output read as text, the shape `-z` gives because a path may hold a newline.
    // Why: a newline cannot split one name, and reading the bytes once avoids a closure per path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = Buffer.from(listed.stdout).toString('utf8');
    // ```
    let names: String = String::from_utf8_lossy(&listed.stdout).into_owned();
    // What: `suffix` is the slash and lockfile name every nested path ends with.
    // Why: stripping it yields the crate root in the same spelling the discovery uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix = `/${LOCKFILE_NAME}`;
    // ```
    let suffix: String = format!("/{LOCKFILE_NAME}");
    let mut roots: Vec<String> = Vec::new();
    for name in names.split('\0') {
        if name == LOCKFILE_NAME {
            roots.push(CATALOG_ROOT_CRATE_DIR.to_string());
        } else if let Some(parent) = name.strip_suffix(&suffix) {
            roots.push(parent.to_string());
        }
    }
    roots.sort();
    roots.dedup();
    // `Ok(roots)` wraps the crate roots in the success variant of `Result`.
    return Ok(roots);
}

/// What:
/// `fn listing_failure(commit, detail) -> String` prints the warning for a failed list of the base's lockfiles and returns the install error text.
/// Why:
/// Both a failed Git status and a stopped run are answered the same way,
/// and the caller needs the error text while a person needs the warning line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingFailure(commit: string, detail: string): string
/// ```
fn listing_failure(
    commit: &str,
    detail: &str,
) -> String {
    eprintln!(
        "{WARNING_LEAD}the lockfiles of the verification base could not be listed at {commit}: {detail}; no version new since the base was checked against the release-age and trust policy"
    );
    return format!(
        "cargo-shadow: the lockfiles of the verification base could not be read at {commit}, so no version new since the base was checked against the release-age and trust policy; the warning above says what happened to that read"
    );
}

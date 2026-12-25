//! What a failed test leaves for a person to see why:
//! the program's log and the compositor's log,
//! in a folder under the checkout's `target`.
//! The picture of the window that goes beside them is taken by the session,
//! which alone can ask the compositor for one.
//!
//! CI uploads what a red window test left there
//! (`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-window.ts`).

/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The test's folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const folder: string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns and may extend,
///     the sibling of the borrowed `Path`.
/// Why:
///     The folder of the evidence is built here and handed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let evidence: string`.
/// ```
use std::path::PathBuf;

/// What:
///     Where the evidence goes,
///     from this crate's own folder:
///     three folders up is the top of the checkout.
///     `&str` is text that is only read.
/// Why:
///     Git ignores `target`,
///     so nothing a failed test leaves can be committed,
///     and the step of CI that runs the window tests reads this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVIDENCE_FROM_THE_CRATE = '../../../target/window-test-evidence/from-the-tests';
/// ```
const EVIDENCE_FROM_THE_CRATE: &str = "../../../target/window-test-evidence/from-the-tests";

/// What:
///     Makes the folder of one test's evidence and copies the two logs of its folder into it,
///     then answers that folder.
///     `pub(crate)` lets the other files of this crate call it and no test.
///     `&Path` lends the test's folder.
///     `Option<PathBuf>` is "a path or nothing":
///     nothing when the folder could not be made.
/// Why:
///     The test's own folder is removed when the test ends,
///     also when it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheLogs(testFolder: string): string | undefined
/// ```
pub(crate) fn keep_the_logs(test_folder: &Path) -> Option<PathBuf> {
    // What:     `Path::new` views a text as a path, `env!("CARGO_MANIFEST_DIR")` is this crate's folder,
    //           written into the program while it is built, and `.join` appends to a path. The `!` marks a
    //           macro, code that writes code, and `::` walks a path of names, as `.` walks an object.
    //           `.file_name()` is the last name of a path, as "a name or nothing", and `?` leaves the
    //           function with nothing when there is none.
    // Why:      Each test keeps a folder of its own, named as its folder is, so two tests never write one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = join(crateFolder, EVIDENCE_FROM_THE_CRATE, basename(testFolder));
    // ```
    let evidence: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(EVIDENCE_FROM_THE_CRATE)
        .join(test_folder.file_name()?);
    // What:     `std::fs::create_dir_all` makes a folder and its missing parents and answers "done or
    //           failed". `&evidence` lends the path, `.ok()` turns that answer into "a value or nothing",
    //           and `?` leaves with nothing when it failed.
    // Why:      A test that already fails must not fail a second time while it cleans up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(evidence, { recursive: true }); } catch { return undefined; }
    // ```
    std::fs::create_dir_all(&evidence).ok()?;
    // What:     `for name in [a, b]` walks a list of the two names, as `for ... of` does.
    // Why:      These are the two logs of a session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const log of ['program.log', 'compositor.log']) { ... }
    // ```
    for log in ["program.log", "compositor.log"] {
        // What:     `std::fs::copy` copies one file and `let _ = ...` discards the answer, "done or
        //           failed".
        // Why:      A session that never started its program has no log of it, which is no second failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { copyFileSync(join(testFolder, log), join(evidence, log)); } catch {}
        // ```
        let _ = std::fs::copy(test_folder.join(log), evidence.join(log));
    }
    // What:     `Some(evidence)` is the "there is a value" case of "a path or nothing". No trailing `;`
    //           would make it the answer too; `return` says it in words.
    // Why:      The session puts the picture of the window beside the logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return evidence;
    // ```
    return Some(evidence);
}

//! What:
//!  Why the object reader does not read a repository:
//!  which of the repository's own files changes what an object name means,
//!  in words for a person.
//! Why:
//!  "a layout the reader does not know" sent three sessions looking for five minutes for a `shallow` file
//!  (issue 7298),
//!  so a refusal says the one reason that applies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function whyNoObjectDatabase(commonDir: string): string;
//! ```

/// Import the answer of a file read that did not give bytes.
/// What:
///  A closed set of reasons,
///  a missing file among them.
/// Why:
///  A missing `packed-refs` names nothing replaced,
///  while one that cannot be read leaves that unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadRefusal } from './a-record-read-with-the-reason-it-was-refused';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal;
/// Import the bounded read of a plain file.
/// What:
///  A function that reads at most the stated number of bytes and never blocks on a pipe.
/// Why:
///  `packed-refs` is a file anybody may write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile } from './a-record-read-with-the-reason-it-was-refused';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
/// Import the two forms of a file path.
/// What:
///  `Path` is borrowed,
///  `PathBuf` is owned.
/// Why:
///  The directory is borrowed and each looked-for file is built from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The largest `packed-refs` file the reader scans for replace refs.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
const PACKED_REFS_LIMIT: u64 = 256 << 20;

/// What:
///  Which of the repository's own files changes what an object name means,
///  as a sentence,
///  or nothing.
///  `Option<String>` is "owned text or nothing".
/// Why:
///  A refusal has to say the one that applies:
///  "a layout the reader does not know" sent three sessions looking for five minutes
///  for a `shallow` file (issue 7298).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyTheObjectsAreReplaced(commonDir: string): string | undefined;
/// ```
pub(crate) fn why_the_objects_are_replaced(common_dir: &Path) -> Option<String> {
    let shallow: PathBuf = common_dir.join("shallow");
    if shallow.exists() {
        // What: `Some(..)` is the "present" case; `format!` builds an owned `String`; `.display()` prints a path.
        // Why:  The person needs the file and the command that ends the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the repository is shallow (${shallow} ...)`;
        // ```
        return Some(format!(
            "the repository is shallow ({} cuts its history), so the object reader stands down; \
             `git fetch --unshallow` brings the whole history back",
            shallow.display()
        ));
    }
    let grafts: PathBuf = common_dir.join("info/grafts");
    if grafts.exists() {
        return Some(format!(
            "{} grafts other parents onto commits, so the object reader stands down",
            grafts.display()
        ));
    }
    let replace_dir: PathBuf = common_dir.join("refs/replace");
    if let Ok(mut entries) = std::fs::read_dir(&replace_dir)
        && entries.next().is_some()
    {
        return Some(format!(
            "{} holds replaced objects, so the object reader stands down",
            replace_dir.display()
        ));
    }
    let packed: PathBuf = common_dir.join("packed-refs");
    return match read_regular_file(packed.as_path(), PACKED_REFS_LIMIT) {
        Ok(bytes) => {
            let mut names_replace_refs: bool = false;
            for window in bytes.windows(b" refs/replace/".len()) {
                if window == b" refs/replace/" {
                    names_replace_refs = true;
                    break;
                }
            }
            if !names_replace_refs {
                return None;
            }
            Some(format!(
                "{} names replaced objects, so the object reader stands down",
                packed.display()
            ))
        }
        Err(ReadRefusal::Missing) => None,
        // `Err(_)` is every other failure; `_` discards which one.
        Err(_) => Some(format!(
            "{} could not be read, so the object reader cannot tell whether objects are replaced",
            packed.display()
        )),
    };
}

/// What:
///  What to say when the database of a repository did not open.
/// Why:
///  The reason the repository's files give,
///  and where they give none (a format or a listing the reader cannot follow),
///  the general sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = whyTheObjectsAreReplaced(commonDir) ?? 'the object database has a layout the reader does not know';
/// ```
pub(crate) fn why_no_object_database(common_dir: &Path) -> String {
    // `if let Some(..)` takes the reason when there is one.
    if let Some(reason) = why_the_objects_are_replaced(common_dir) {
        return reason;
    }
    // `String::from` copies the fixed sentence into owned text.
    return String::from("the object database has a layout the reader does not know");
}

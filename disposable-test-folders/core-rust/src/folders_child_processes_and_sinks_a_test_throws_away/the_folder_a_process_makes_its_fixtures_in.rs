//! What:
//!  The folder one process makes its fixtures in,
//!  which that process made itself.
//! Why:
//!  A process number comes back,
//!  and a build folder can outlive the machine that used it:
//!  the test machines at GitHub keep theirs from run to run,
//!  and there a control met the record its own name had left under the same number 48 minutes earlier
//!  and failed on it.
//!  A folder that is made and not merely found holds nothing of another process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-folder-a-process-makes-its-fixtures-in.ts: aFolderMadeForProcess(base, number)
//! ```

/// What:
///  `Path` is the borrowed path and `PathBuf` the owned one.
/// Why:
///  The root is only looked at,
///  and the folder made below it is handed back for the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string there.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The number the second name for one process number ends in.
/// Why:
///  The first name carries none,
///  so the next one a person reads is the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND = 2;
/// ```
const SECOND: u32 = 2;

/// What:
///  Make a folder for process `number` under `base` and answer its path:
///  `process-<number>`,
///  or `process-<number>-2` and so on when an earlier name is taken.
/// Why:
///  `create_dir` fails on a name that stands,
///  so the folder it made is this process's alone,
///  with no lock.
///  An empty folder of that name is removed first,
///  because nearly every process leaves one and their names would otherwise grow with every run;
///  `remove_dir` refuses a folder that holds anything,
///  so nothing another process wrote is ever removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderMadeForProcess(base: string, number: number): string;
/// // for each name: try { rmdirSync(name) } catch {}  try { mkdirSync(name); return name; } catch { /* taken: next */ }
/// ```
pub(super) fn a_folder_made_for_process(
    base: &Path,
    number: u32,
) -> std::io::Result<PathBuf> {
    let mut wanted: PathBuf = base.join(format!("process-{number}"));
    let mut next: u32 = SECOND;
    loop {
        // What: the answer is dropped on purpose: a missing folder and a folder that holds something are both fine.
        // Why: only the making below decides whether the name is this process's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmdirSync(wanted); } catch { /* nothing there, or not empty */ }
        // ```
        let _emptied: std::io::Result<()> = std::fs::remove_dir(&wanted);
        match std::fs::create_dir(&wanted) {
            Ok(()) => return Ok(wanted),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                wanted = base.join(format!("process-{number}-{next}"));
                next += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
#[path = "the_folder_a_process_makes_its_fixtures_in_tests.rs"]
mod tests;

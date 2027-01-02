//! What:
//!  Finds an executable program on the `PATH` of the test process.
//! Why:
//!  Tests of several packages need a real program such as `node` on their own `PATH`,
//!  and the lookup stood as a copy in each test file.

/// Import the environment call that reads `PATH` and splits it into folders.
/// What:
///  `std::env` reads the process's `PATH` as operating-system text and splits it with the platform separator.
///  Its sibling is `std::process::Command::env`,
///  which sets one child's variable instead of reading this process's.
/// Why:
///  The helper searches the folders this test process was started with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.PATH.
/// ```
use std::env;

/// Import the filesystem call that reads a candidate's metadata.
/// What:
///  `std::fs` reads whether a candidate exists,
///  is a regular file and whether it is executable.
///  Its sibling is `std::path`,
///  which joins the candidate path without touching disk.
/// Why:
///  Only an executable regular file is a program this process can start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import `PermissionsExt` to read a file's Unix permission bits,
/// on Unix only.
/// What:
///  `PermissionsExt::mode` answers the permission bits of a file.
///  Its sibling is the portable `readonly`,
///  which cannot tell whether a file may be executed.
/// Why:
///  On Unix a candidate must have at least one execute bit set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statSync(candidate).mode & 0o111.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the owned path type.
/// What:
///  `PathBuf` owns one filesystem path.
///  Its sibling `Path` borrows one,
///  and `String` cannot carry a path that is not UTF-8.
/// Why:
///  A candidate joined from a `PATH` folder is an owned path the caller keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Find an executable program called `name` on this test process's `PATH`.
/// What:
///  `program_on_path` walks the folders of `PATH` in order,
///  joins `name` to each,
///  and answers the first regular file that is executable (any file on Windows).
///  It panics when `PATH` is absent or no folder holds such a program.
/// Why:
///  A test that starts a real program names it by one call,
///  instead of repeating the directory walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programOnPath = (name: string) => {
///   const path = process.env.PATH;
///   if (!path) throw new Error(`PATH is not set, so ${name} cannot be found`);
///   for (const folder of path.split(':')) {
///     const candidate = join(folder, name);
///     if (isExecutableFile(candidate)) return candidate;
///   }
///   throw new Error(`no executable ${name} on PATH`);
/// };
/// ```
pub fn program_on_path(name: &str) -> PathBuf {
    // What: the `PATH` value this process carries, or a panic naming the missing program.
    // Why:  without a search list no folder can hold the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = process.env.PATH;
    // if (!path) throw new Error(`PATH is not set, so ${name} cannot be found`);
    // ```
    let Some(path) = env::var_os("PATH") else {
        panic!("PATH is not set, so {name} cannot be found");
    };
    // What: each folder of the search list, in order.
    // Why:  the first executable candidate is the program this process would start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of path.split(path.delimiter)) { ... }
    // ```
    for folder in env::split_paths(path.as_os_str()) {
        // What: this folder's candidate path for the program.
        // Why:  joining needs an owned path because `PATH` folders may outlive one temporary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(folder, name);
        // ```
        let candidate: PathBuf = folder.join(name);
        // What: the candidate's metadata when it exists.
        // Why:  a missing candidate is skipped and the next folder is tried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const metadata = statSync(candidate); ... } catch {}
        // ```
        if let Ok(metadata) = fs::metadata(candidate.as_path()) {
            // What: a candidate that is not a regular file cannot be started.
            // Why:  a folder or device named `name` is skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!metadata.isFile()) continue;
            // ```
            if !metadata.is_file() {
                continue;
            }
            // What: on Unix the candidate must carry at least one execute bit.
            // Why:  a regular file without it cannot be started.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((metadata.mode & 0o111) === 0) continue;
            // ```
            #[cfg(unix)]
            if metadata.permissions().mode() & 0o111 == 0 {
                continue;
            }
            // What: the first executable regular file found on `PATH`.
            // Why:  this is the program the test process would start for `name`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return candidate;
            // ```
            return candidate;
        }
    }
    panic!("no executable {name} on PATH");
}

/// Find `node` on this test process's `PATH`.
/// What:
///  `node_on_path` answers the path of the first executable `node` on `PATH`,
///  through `program_on_path`.
/// Why:
///  Comparison tests run both the Rust program and today's TypeScript program with the same Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => programOnPath('node');
/// ```
pub fn node_on_path() -> PathBuf {
    // What: the executable `node` found on this process's search list.
    // Why:  every test that starts today's TypeScript program needs the same Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return programOnPath('node');
    // ```
    return program_on_path("node");
}

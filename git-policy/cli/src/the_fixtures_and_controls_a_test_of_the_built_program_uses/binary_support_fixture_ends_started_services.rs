//! What:
//!  Ending the programs that run from a fixture's own folder.
//! Why:
//!  A wrapped command that finds no commit service starts one detached:
//!  it is no child of the test process and its working folder is `/`,
//!  so neither killing the fixture's children nor `end_processes_working_in` ends it.
//!  What it still says of its fixture is the program it runs,
//!  the wrapper linked into the fixture's folder.
//!  On 2026-12-24 one run of the built-program tests left thirteen such services alive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function endTheProgramsRunningFrom(root: string): number[];
//! ```

/// The time a killed process is given to leave the process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REAPING } from './binary_support_observation_bound';
/// ```
use crate::support_observation_bound::REAPING;

/// What:
///     `Path` is a borrowed view of a file path and `PathBuf` an owned one,
///     from the standard library.
/// Why:
///     The fixture's folder is compared with each program's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `root` with every link in the folders above it followed,
///     which is how `/proc` writes a program's path.
/// Why:
///     The folder itself may already be removed,
///     so only its parent is asked,
///     and the name is put back on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asTheProcessTableWritesIt(root: string): string;
/// ```
fn as_the_process_table_writes_it(root: &Path) -> PathBuf {
    // What:     `if let (Some(a), Some(b)) = (..) && let Ok(c) = ..` enters the block only when the folder has a
    //           parent and a name, and the parent can be resolved; `Some` is "there is one" and `Ok` is "it worked".
    // Why:      A root without them is compared as it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return join(realpathSync(dirname(root)), basename(root)); } catch { return root; }
    // ```
    if let (Some(parent), Some(name)) = (root.parent(), root.file_name())
        && let Ok(resolved) = std::fs::canonicalize(parent)
    {
        return resolved.join(name);
    }
    // What:     `.to_path_buf()` copies the borrowed path into an owned one.
    // Why:      The function answers an owned path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return root;
    // ```
    return root.to_path_buf();
}

/// What:
///     The ids of the other processes whose program file is inside `root`.
/// Why:
///     The program link of a process stays after its working folder moved to `/` and after the file was deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsRunningFrom(root: string): number[];
/// ```
fn programs_running_from(root: &Path) -> Vec<i32> {
    // What:     `Vec::new()` is an empty growable array of `i32`, the signed process id that `kill` takes (not `u32`).
    // Why:      The ids found are collected here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: number[] = [];
    // ```
    let mut found: Vec<i32> = Vec::new();
    // What:     `let Ok(..) = .. else { return found; }` takes the listing out, and answers the empty list when the
    //           process table cannot be read, as on a system with no `/proc`.
    // Why:      A fixture's end has nothing better to do then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing; try { listing = readdirSync('/proc'); } catch { return found; }
    // ```
    let Ok(listing) = std::fs::read_dir("/proc") else {
        return found;
    };
    // What:     `.flatten()` skips the entries that could not be read.
    // Why:      A process can end while the table is listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of listing) {
    // ```
    for entry in listing.flatten() {
        // What:     the folder's name is taken as a number, and another name goes to the next entry;
        //           `|name| ...` is a closure like `(name) => ...`.
        // Why:      `/proc` also holds folders that are no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = Number(entry.name); if (Number.isNaN(pid)) continue;
        // ```
        let Some(pid) = entry.file_name().to_str().and_then(|name| {
            return name.parse::<i32>().ok();
        }) else {
            continue;
        };
        // What:     `read_link` reads where the `exe` link points; another account's process refuses and is skipped.
        // Why:      This is the program the process runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let program; try { program = readlinkSync(`/proc/${pid}/exe`); } catch { continue; }
        // ```
        let Ok(program) = std::fs::read_link(entry.path().join("exe")) else {
            continue;
        };
        // What:     `id()` is this process's own number; it is `u32`, so `cast_signed` views it as the `i32` the
        //           listing gave. `starts_with` compares whole folder names.
        // Why:      The test process is never ended by its own fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pid !== process.pid && isInside(program, root)) found.push(pid);
        // ```
        if pid != std::process::id().cast_signed() && program.starts_with(root) {
            found.push(pid);
        }
    }
    return found;
}

/// What:
///     Kill every program running from `root`,
///     look again until none is left or `REAPING` has passed,
///     and answer the ids still there,
///     an empty list when all are gone.
/// Why:
///     A killed process leaves the table a moment later,
///     and a service may have started another between two looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheProgramsRunningFrom(root: string): number[];
/// ```
pub fn end_the_programs_running_from(root: &Path) -> Vec<i32> {
    // What:     `&` lends the path to the helper.
    // Why:      Both looks compare against the same resolved folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = asTheProcessTableWritesIt(root);
    // ```
    let folder: PathBuf = as_the_process_table_writes_it(root);
    // What:     `Instant` is a point on a clock that only moves forward.
    // Why:      The loop below ends after a bounded time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    // What:     `loop` repeats until a `return`.
    // Why:      Kill and look again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) {
    // ```
    loop {
        let running: Vec<i32> = programs_running_from(folder.as_path());
        if running.is_empty() || began.elapsed() >= REAPING {
            return running;
        }
        // What:     `&running` walks the list by reference and `*pid` reads the number behind it; `unsafe` marks
        //           the call into the C library.
        // Why:      A detached service has no handle to end it by, only its number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pid of running) process.kill(pid, 'SIGKILL');
        // ```
        for pid in &running {
            unsafe { libc::kill(*pid, libc::SIGKILL) };
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

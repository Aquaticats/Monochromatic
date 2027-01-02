//! What:
//! The one place that replaces the running process with the real tool.
//! Why:
//! Replacing (instead of starting a child and waiting) keeps the real tool's exit code,
//! signals and terminal behavior exactly as they are
//! and leaves no extra process behind,
//! so the shadow adds almost no latency.
//! The replacement is made with `execve` itself and not with `Command::exec`:
//! `Command::exec` ends in `execvp`,
//! which answers a file the kernel refuses by running `/bin/sh` on it,
//! so a shell printed a message about a descriptor instead of this crate's line
//! (`exec_directly.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // launch.ts
//! export function replaceProcess(program: string, args: string[]): StartFault { ... }
//! // Node cannot replace its own process; the closest thing is spawnSync with stdio: 'inherit' and process.exit(code).
//! ```

/// What:
/// `use std::ffi::OsString;` imports the owned text type the operating system uses for arguments and file names.
/// The siblings are `String` (always valid UTF-8) and `Vec<u8>` (raw bytes).
/// Why:
/// Search patterns and file names may be invalid UTF-8.
/// `OsString` carries them byte for byte,
/// where `String` would reject or alter them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS strings are UTF-16; Node cannot carry arbitrary bytes in argv, so the problem never shows up.
/// ```
use std::ffi::OsString;

/// What:
/// `use std::io::Error;` imports the error type a system call that failed answers with.
/// Why:
/// A failed launch is reported as that error,
/// wrapped in the reason the caller prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors are plain Error objects in TS.
/// ```
use std::io::Error;

/// Imports the borrowed operating-system text type,
/// which carries the tool's name (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;

/// Imports `Path` (a borrowed read-only file path).
use std::path::Path;

/// Imports the system call that starts the program with no shell in between,
/// and the record it takes.
use crate::exec_directly::{
    DirectStart,
    exec_directly,
};
/// Imports the reason a start did not happen and the two names its parts carry.
use crate::refused_start::StartFault;
/// Imports the check of the chosen program and the arrival marker of its start:
/// the variable the marker travels in,
/// the two start modes,
/// the value a marker holds,
/// and the marker this process inherited,
/// whose count a chain of starts carries on.
use crate::shadow_identity::{
    ARRIVAL_VARIABLE,
    StartMode,
    Vetted,
    arrival_in_this_environment,
    arrival_value,
    vet,
};

/// What:
/// `pub fn replace_process(program: &Path, arguments: &[OsString], tool: &str) -> StartFault` starts the real tool
/// and never returns at all when everything works.
/// `tool` is the name this shadow was started under,
/// which the arrival marker of the start names so the program reached can tell this tool from another.
/// Why:
/// On success the kernel swaps this process's code for the real tool,
/// so there is no later line to run.
/// If we ever get a return value,
/// either the start check refused the program
/// (a shadow,
/// or a file the system would not open) or the start itself failed,
/// and the reason says which:
/// a program that is gone keeps the system's `NotFound`,
/// and a shadow's sentence travels in its own arm.
/// Gotcha:
/// A function whose success path never returns has no TypeScript analogue.
/// Read the return value as "this is only what went wrong".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceProcess(program: string, args: string[]): StartFault {
///   // Not possible in Node; the nearest idea is: spawn the program, then exit with its code.
/// }
/// ```
pub fn replace_process(
    program: &Path,
    arguments: &[OsString],
    tool: &str,
) -> StartFault {
    // What:     `vet(program, tool)` opens the chosen program and refuses it when it is a shadow or leads to one;
    // `vetted.exec_target()` then answers the path that starts the very file that was checked,
    // under the name the caller used.
    // Why:      A path can be made to name a shadow between the lookup and the start (`shadow_identity.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vetted = vet(program, tool);
    // ```
    let vetted: Vetted = match vet(program, OsStr::new(tool)) {
        Ok(checked) => checked,
        // What:     `StartFault::from(refusal)` is the start check's refusal, turned into the reason this function
        // returns.
        // Why:      The caller prints the reason in the parts every refused start prints, and a program that is gone
        // keeps the system's `NotFound`.
        Err(refusal) => return StartFault::from(refusal),
    };

    // What:     `arrival_for_exec(tool)` builds the marker a shadow further down reads to know that a shadow started
    // it, under which name, and at which start of its chain.
    // Why:      The start does not go through `Command`, which is what `mark_start` adds that marker to on the spawn
    // path, so this path builds it and hands it to the environment itself.
    let arrival: String = arrival_for_exec(tool);

    // What:     `vetted.exec_target()` is the path the kernel is given: `/proc/self/fd/<n>` for the file that was
    // checked while open, or the path the program was found at.
    // Why:      Starting the checked inode is what closes the window between the check and the start.
    let target: OsString = vetted.exec_target();

    // What:     `exec_directly(...)` hands the kernel the path, the name the caller used as `argv[0]`, every
    // argument and the environment with the marker added, and answers only when the start failed.
    // Why:      This is the launch, and the error is the one answer the caller below describes.
    let error: Error = exec_directly(DirectStart {
        program: target.as_os_str(),
        argument_zero: vetted.named().as_os_str(),
        arguments,
        added_variable: ARRIVAL_VARIABLE,
        added_value: &arrival,
    });

    // What:     `StartFault::System { error }` wraps the system's own answer, kind and text together.
    // Why:      The line the caller prints chooses what to say about the cause by those two.
    return StartFault::System {
        error,
    };
}

/// What:
/// `fn arrival_for_exec(tool: &str) -> String` is the arrival marker this start puts in the environment of the program
/// it replaces itself with,
/// naming the tool this start looked up.
/// Why:
/// The spawn path adds the same marker through `mark_start`,
/// which writes it to a `Command`'s environment;
/// this path has no `Command`,
/// because it calls `execve` itself,
/// so it builds the same value here:
/// the count this shadow inherited,
/// plus this start,
/// and the two must agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function arrivalForExec(tool: string): string {
///   const inherited = arrivalAtThisProcess()?.hops ?? 0;
///   return arrivalValue('exec', tool, inherited + 1);
/// }
/// ```
fn arrival_for_exec(tool: &str) -> String {
    // What:     This starts at zero and is overwritten by the count this shadow inherited, when it inherited one.
    // Why:      The first shadow of a chain writes one, and each further start of the same chain writes the next
    // number, so the count never restarts inside a chain.
    let mut hops_in: u32 = 0;
    // What:     `if let Some(found) = ... && let Some(hops) = found.hops` runs the block when the marker names this
    // very process and counts the starts of its chain.
    // Why:      The count is read whoever the marker was written for, because a program this shadow started can run the
    // next shadow as its own child: that shadow is not the process the marker names, and a count that started again at
    // one there would never reach the cap.
    if let Some(found) = arrival_in_this_environment()
        && let Some(hops) = found.hops
    {
        hops_in = hops;
    }
    // What:     `hops_in + 1` counts this start, and the marker goes into the started program's environment only.
    // Why:      A chain that changes its name at every start never repeats one, so only a count ends it.
    return arrival_value(StartMode::Exec, tool, hops_in + 1, crate::own_identity());
}

//! What:
//! The pass that ends each rootless Podman pause process shown to be dead,
//! and says how many it kept and why.
//! Why:
//! Rootless Podman leaves one pause process for every runtime folder it was given and nothing ends the orphans,
//! each of which holds a user namespace and a copy of every mount of the computer
//! (`doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md`).
//!
//! The files of the pass,
//! each using only the ones before it:
//! the calls a stand-in replaces (`kernel.rs`),
//! what tells a pause process from another (`identity.rs`),
//! the reading of the process table (`table.rs`),
//! the reading of every `pause.pid` (`runtime_folders.rs`),
//! the judgement over what was read (`judgement.rs`),
//! one look at the computer (`look.rs`),
//! and the lines a pass ends with (`report.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function endDeadPauseProcesses(env: PauseEnvironment, scope: Scope, dryRun: boolean, deadline: Deadline): string[]
//! ```

/// The line a removal prints as it happens.
use crate::lean::report_lines::emit;
/// The run's deadline,
/// which no signal is sent after.
use monochromatic_old_leftover_removal::deadline::Deadline;
/// What:
///     `Path` is a borrowed file system path and `PathBuf` an owned one.
/// Why:
///     The environment owns the folders it was built with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What tells a pause process from another.
mod identity;
/// Which groups of pause processes are dead.
mod judgement;
/// The calls into the kernel that a test replaces.
mod kernel;
/// One look at the computer:
/// table,
/// names and judgement.
mod look;
/// The lines a pass ends with.
mod report;
/// The processes that an existing `pause.pid` names.
mod runtime_folders;
/// The process table read once.
mod table;

/// Imports the judgement's answer for one group of pause processes.
use self::judgement::Group;
/// What:
///     `pub use` hands on names of a module declared here.
/// Why:
///     A test builds a stand-in for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type Held, type Kernel, RealKernel } from './lean-pause-processes/kernel.ts'
/// ```
pub use self::kernel::{
    Held,
    Kernel,
    RealKernel,
};
/// Imports one look at the computer.
use self::look::{
    Look,
    look,
};
/// Imports the lines a pass ends with.
use self::report::{
    Tally,
    summary_lines,
};

/// Which pause processes a pass may end.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Scope {
    /// Every one that is shown to be dead,
    /// as a run of `lean run` asks.
    Every,
    /// The one that the `pause.pid` of this runtime folder names,
    /// for a program that made the folder and is about to delete it:
    /// that file does not count as naming it,
    /// and its age does not either.
    OfARuntimeFolderBeingDeleted(
        /// The folder.
        PathBuf,
    ),
}

/// Everything the pass reads of the computer,
/// so that a test states all of it.
pub struct PauseEnvironment<'a> {
    /// The process table,
    /// `/proc` on the computer.
    pub proc_root: PathBuf,
    /// The user id of this account.
    pub own_uid: u32,
    /// The paths the system's `catatonit` is installed at.
    pub catatonit_programs: Vec<PathBuf>,
    /// The paths the system's `podman` is installed at.
    pub podman_programs: Vec<PathBuf>,
    /// The runtime folders asked whatever any process refers to.
    pub runtime_folders: Vec<PathBuf>,
    /// The clock ticks in a second,
    /// the unit of a process's start time.
    pub ticks_per_second: u64,
    /// What:
    ///     `&'a dyn Kernel` is a borrowed value of any type that has the methods of `Kernel`;
    ///     `'a` says the borrow lasts as long as this value.
    /// Why:
    ///     A test hands in one that signals nothing.
    pub kernel: &'a dyn Kernel,
}

/// Construction for the computer this program runs on.
impl PauseEnvironment<'static> {
    /// The real process table,
    /// programs and runtime folders.
    pub fn real() -> PauseEnvironment<'static> {
        // What: `geteuid().as_raw()` is the effective user id as a plain number.
        // Why: a pause process of this account runs as it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uid = process.geteuid()
        // ```
        let uid: u32 = rustix::process::geteuid().as_raw();
        // The default runtime folder of the account and the one Podman falls back to without it.
        let mut folders: Vec<PathBuf> = vec![
            PathBuf::from(format!("/run/user/{uid}")),
            PathBuf::from(format!("/tmp/storage-run-{uid}")),
        ];
        // What: `var_os` reads one variable of this process's own environment, `None` when it is unset.
        // Why: the folder a Podman command started from here would use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (process.env.XDG_RUNTIME_DIR) folders.push(process.env.XDG_RUNTIME_DIR)
        // ```
        if let Some(own) = std::env::var_os("XDG_RUNTIME_DIR") {
            folders.push(PathBuf::from(own));
        }
        // What: the struct literal is the value this function returns; `&RealKernel` lends a value that lives for the whole program.
        // Why: these are the places the Podman source executes `catatonit` from, and where the distributions install it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { procRoot: '/proc', ownUid: uid, ... }
        // ```
        return PauseEnvironment {
            proc_root: PathBuf::from("/proc"),
            own_uid: uid,
            catatonit_programs: paths_of(&[
                "/usr/libexec/podman/catatonit",
                "/usr/lib/podman/catatonit",
                "/usr/libexec/catatonit/catatonit",
                "/usr/bin/catatonit",
            ]),
            podman_programs: paths_of(&["/usr/bin/podman"]),
            runtime_folders: folders,
            ticks_per_second: rustix::param::clock_ticks_per_second(),
            kernel: &RealKernel,
        };
    }
}

/// What:
///     `fn paths_of(texts: &[&str]) -> Vec<PathBuf>` turns borrowed texts into owned paths.
/// Why:
///     The program lists read as lists of text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathsOf = (texts: string[]) => [...texts]
/// ```
fn paths_of(texts: &[&str]) -> Vec<PathBuf> {
    // What: `Vec::new()` is an empty growable array.
    // Why: one path is added for each text.
    let mut paths: Vec<PathBuf> = Vec::new();
    for text in texts {
        paths.push(PathBuf::from(text));
    }
    return paths;
}

/// What:
///     `pub fn end_dead_pause_processes(..) -> Vec<String>` judges the pause processes of this account,
///     ends the dead groups of the scope,
///     and returns the summary lines.
///     Each process ended (or,
///     in a dry run,
///     that would be ended) has a line of its own,
///     printed as it happens.
/// Why:
///     It is what `lean run` and the command for a runtime folder both call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function endDeadPauseProcesses(env: PauseEnvironment, scope: Scope, dryRun: boolean, deadline: Deadline): string[]
/// ```
pub fn end_dead_pause_processes(
    environment: &PauseEnvironment<'_>,
    scope: &Scope,
    dry_run: bool,
    deadline: &Deadline,
) -> Vec<String> {
    // What: `match` takes the two sides of a `Result`: the look, or the reason nothing could be judged.
    // Why: a table, a `pause.pid` or a namespace that could not be read ends nothing at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let first; try { first = look(environment, scope, deadline) } catch (why) { return [`... ${why}`] }
    // ```
    let first: Look = match look(environment, scope, deadline) {
        Ok(found) => found,
        Err(why) => {
            return vec![format!(
                "podman pause processes: nothing was ended and nothing was judged, because {why}"
            )];
        }
    };
    let mut tally: Tally = Tally::default();
    // Printed lines are also collected here, as every removal of a run does.
    let mut log: Vec<String> = Vec::new();
    // What: `&first.groups` lends the list; the loop only reads each group.
    // Why: one group is all pause processes that share a namespace, ended together or not at all.
    for group in &first.groups {
        // What: `if let Some(reason)` runs when the group has a reason to stay.
        // Why: every member of it is counted under that reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (group.kept !== undefined) { tally.keep(group.kept, group.members.length); continue }
        // ```
        if let Some(reason) = group.kept {
            tally.keep(reason.text(), group.members.len());
            continue;
        }
        if deadline.passed() {
            tally.cut = true;
            tally.keep(
                "the run's deadline passed before this run came to them",
                group.members.len(),
            );
            continue;
        }
        if dry_run {
            for member in &group.members {
                emit(&mut log, report::proof_line("would end", member, group));
            }
            tally.end(group.members.len());
            continue;
        }
        end_one_group(environment, scope, deadline, group, &mut tally, &mut log);
    }
    return summary_lines(&tally, dry_run);
}

/// What:
///     `fn end_one_group(..)` takes a handle on every member,
///     looks at the computer again and signals the members only when the second look still finds them dead.
///     `&mut Tally` lends the counts so this function can add to them.
/// Why:
///     A command may have joined since the first look.
///     The handle is taken before the second look,
///     so what the second look reads is the process the signal reaches:
///     a number given to another process in between is never hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endOneGroup(env, scope, deadline, group, tally, log): void
/// ```
fn end_one_group(
    environment: &PauseEnvironment<'_>,
    scope: &Scope,
    deadline: &Deadline,
    group: &Group,
    tally: &mut Tally,
    log: &mut Vec<String>,
) {
    // What: `Box<dyn Held>` is an owned value of any type that has the methods of `Held`.
    // Why: a test's handle and the kernel's are different types.
    let mut handles: Vec<Box<dyn Held>> = Vec::new();
    for member in &group.members {
        // What: `hold` answers a handle or the reason there is none.
        // Why: a member that cannot be held cannot be signalled safely, and then none of its group is.
        match environment.kernel.hold(member.pid) {
            Ok(handle) => handles.push(handle),
            Err(why) => {
                emit(
                    log,
                    format!("pause process {} is kept with its group: {why}", member.pid),
                );
                tally.keep("no handle on a member could be taken", group.members.len());
                return;
            }
        }
    }
    // What: `match` takes the two sides of the second look's `Result`; `Err(_)` ignores the reason.
    // Why: a second look that cannot be made ends nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let unchanged; try { unchanged = look(env, scope, deadline).stillDead(group) } catch { unchanged = false }
    // ```
    let unchanged: bool = match look(environment, scope, deadline) {
        Ok(second) => second.still_dead(group),
        Err(_) => false,
    };
    if !unchanged {
        tally.keep(
            "changed between the first look and the signal",
            group.members.len(),
        );
        return;
    }
    for (handle, member) in handles.iter().zip(&group.members) {
        match handle.end() {
            Ok(()) => {
                emit(log, report::proof_line("ended", member, group));
                tally.end(1);
            }
            Err(why) => {
                emit(
                    log,
                    format!("pause process {} could not be ended: {why}", member.pid),
                );
                tally.keep("the signal was refused", 1);
            }
        }
    }
}

/// What:
///     `fn runtime_folder_pause_file(folder: &Path) -> PathBuf` is where Podman keeps the pause process's number.
/// Why:
///     The reading of every folder and the scope of one folder name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pauseFile = (folder: string) => join(folder, 'libpod', 'tmp', 'pause.pid')
/// ```
fn runtime_folder_pause_file(folder: &Path) -> PathBuf {
    return folder.join("libpod").join("tmp").join("pause.pid");
}

/// The tests of the pass,
/// on a stand-in for the process table.
#[cfg(test)]
#[path = "pause_processes_tests.rs"]
mod pause_processes_tests;

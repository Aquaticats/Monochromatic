//! What:
//! The `lean` subcommand of `podman-shadow`:
//! its options and the three actions it runs,
//! one pass,
//! the end of a runtime folder's pause process,
//! and an install of the hourly timer.
//! Why:
//! These were the whole program `podman-lean`,
//! and they keep its options,
//! output and exit statuses under the subcommand.

/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// A folder named on the command line is kept as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::PathBuf;

/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The deadline is given in minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use clap::{Args, Subcommand};` imports the two derive macros that read the options and commands from types.
/// Why:
/// `clap` is the command line library most used in Rust;
/// it writes `--help`,
/// `--version` and the refusal of a mistyped word from one description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from '@optique/run';
/// ```
use clap::{
    Args,
    Subcommand,
};

/// What:
/// `use monochromatic_old_leftover_removal::deadline::Deadline;` imports the bound of a step.
/// Why:
/// The one-folder command has the default bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from 'old-leftover-removal';
/// ```
use monochromatic_old_leftover_removal::deadline::Deadline;

/// What:
/// `use crate::lean::age_bars::PASS_DEADLINE_SECONDS;` imports the default bound of a pass.
/// Why:
/// It applies when none is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PASS_DEADLINE_SECONDS } from './age_bars.ts';
/// ```
use crate::lean::age_bars::PASS_DEADLINE_SECONDS;

/// What:
/// `use crate::lean::pass::{Pass, run_pass, state_directory};` imports the pass,
/// what it is asked to do and where its record lives.
/// Why:
/// The command line becomes one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pass, runPass, stateDirectory } from './pass.ts';
/// ```
use crate::lean::pass::{
    Pass,
    run_pass,
    state_directory,
};

/// What:
/// `use crate::lean::pause_processes::{PauseEnvironment, Scope, end_dead_pause_processes};` imports the step over pause processes.
/// Why:
/// One command ends the process of one runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PauseEnvironment, endDeadPauseProcesses } from './pause_processes.ts';
/// ```
use crate::lean::pause_processes::{
    PauseEnvironment,
    Scope,
    end_dead_pause_processes,
};


/// What:
/// `use crate::lean::report_lines::summary_line;` imports the writer of a summary line.
/// Why:
/// The one-folder command prints what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { summaryLine } from './report_lines.ts';
/// ```
use crate::lean::report_lines::summary_line;


/// What:
///     `LeanArguments` is the command line of the `lean` subcommand as a type.
///     `#[derive(Args, Debug)]` writes the reader of it from the fields,
///     and the `///` text on a field is its help.
/// Why:
///     Help,
///     checks and the code that reads the options cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeanArguments = { dryRun: boolean; deadlineMinutes?: number; repository?: string; command?: LeanSubcommand };
/// ```
#[derive(Args, Debug)]
pub struct LeanArguments {
    /// Remove nothing and end no process;
    /// name what a pass would remove.
    #[arg(long)]
    dry_run: bool,
    /// Start no removal after this many minutes (default 300).
    #[arg(long)]
    deadline_minutes: Option<u64>,
    /// A folder of the repository whose sources name the images and volumes to keep,
    /// in addition to every remembered checkout.
    #[arg(long)]
    repository: Option<PathBuf>,
    /// A command other than the pass.
    #[command(subcommand)]
    command: Option<LeanSubcommand>,
}

/// What:
///     `LeanSubcommand` lists the commands besides the pass;
///     an `enum` is one of the listed kinds,
///     each with its fields.
/// Why:
///     A program that made a runtime folder ends that folder's pause process before deleting it,
///     and the transient service unit runs the hidden loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeanSubcommand =
///   | { kind: 'end-pause-process'; runtimeFolder: string; dryRun: boolean }
///   | { kind: 'service-run' };
/// ```
#[derive(Subcommand, Debug)]
enum LeanSubcommand {
    /// End the Podman pause process of a runtime folder that its maker is about to delete,
    /// when nothing else needs it.
    EndPauseProcess {
        /// The folder that was given to Podman as XDG_RUNTIME_DIR.
        #[arg(long)]
        runtime_folder: PathBuf,
        /// End nothing;
        /// say what would be ended.
        #[arg(long)]
        dry_run: bool,
    },
    /// The hidden loop the transient service unit runs.
    #[command(hide = true)]
    ServiceRun,
}

/// What:
///     `run_lean` runs what the parsed `lean` subcommand asks;
///     the `i32` is the status the process ends with.
/// Why:
///     The subcommand's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLean(arguments: LeanArguments): number
/// ```
pub fn run_lean(arguments: LeanArguments) -> i32 {
    if matches!(arguments.command, Some(LeanSubcommand::ServiceRun)) {
        return crate::lean::automatic_cleaning::service_loop::run_the_service();
    }
    if let Some(LeanSubcommand::EndPauseProcess {
        runtime_folder,
        dry_run,
    }) = arguments.command
    {
        // What: `std::path::absolute` makes a relative path whole from the current folder; `unwrap_or` keeps the given
        // one when that cannot be done.
        // Why: the folder is compared with the paths processes name.
        let folder: PathBuf = std::path::absolute(&runtime_folder).unwrap_or(runtime_folder);
        let deadline: Deadline = Deadline::after(Duration::from_secs(PASS_DEADLINE_SECONDS));
        for line in end_dead_pause_processes(
            &PauseEnvironment::real(),
            &Scope::OfARuntimeFolderBeingDeleted(folder),
            dry_run,
            &deadline,
        ) {
            summary_line(&line);
        }
        return 0;
    }
    let seconds: u64 = match arguments.deadline_minutes {
        Some(minutes) => minutes.saturating_mul(60),
        None => PASS_DEADLINE_SECONDS,
    };
    let pass: Pass = Pass {
        dry_run: arguments.dry_run,
        limit: Duration::from_secs(seconds),
        repository: arguments.repository,
        state: state_directory(),
    };
    return i32::from(run_pass(
        &pass,
        real_podman_for_a_pass().as_path(),
        &PauseEnvironment::real(),
        &mut summary_line,
    ));
}

/// What:
/// `real_podman_for_a_pass` finds the first `podman` on PATH that is not this shadow or another shadow.
/// Why:
/// A pass must call the real program and never wake the shadow in front,
/// while a control puts its stand-in first on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realPodmanForAPass = (): string => findInPath('podman', process.env.PATH, ownRealPath(), []) ?? 'podman';
/// ```
fn real_podman_for_a_pass() -> PathBuf {
    let own: PathBuf = match std::env::current_exe() {
        Ok(executable) => std::fs::canonicalize(&executable).unwrap_or(executable),
        Err(_) => PathBuf::new(),
    };
    if let Some(path_value) = std::env::var_os("PATH")
        && let Some(found) = crate::lookup::find_in_path("podman", path_value, &own, &[])
    {
        return found;
    }
    return PathBuf::from("podman");
}

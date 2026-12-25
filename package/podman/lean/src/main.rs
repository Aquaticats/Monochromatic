//! The program `podman-lean`:
//! it reads the command line and runs one pass.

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
/// `use std::process::ExitCode;` imports the status a program ends with.
/// Why:
/// The status of the pass is the program's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode
/// ```
use std::process::ExitCode;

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
/// `use clap::{Parser, Subcommand};` imports the two derive macros that read the command line from a type.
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
    Parser,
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
/// `use podman_lean::age_bars::PASS_DEADLINE_SECONDS;` imports the default bound of a pass.
/// Why:
/// It applies when none is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PASS_DEADLINE_SECONDS } from './age_bars.ts';
/// ```
use podman_lean::age_bars::PASS_DEADLINE_SECONDS;

/// What:
/// `use podman_lean::pass::{Pass, run_pass, state_directory};` imports the pass,
/// what it is asked to do and where its record lives.
/// Why:
/// The command line becomes one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pass, runPass, stateDirectory } from './pass.ts';
/// ```
use podman_lean::pass::{
    Pass,
    run_pass,
    state_directory,
};

/// What:
/// `use podman_lean::pause_processes::{PauseEnvironment, Scope, end_dead_pause_processes};` imports the step over pause processes.
/// Why:
/// One command ends the process of one runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PauseEnvironment, endDeadPauseProcesses } from './pause_processes.ts';
/// ```
use podman_lean::pause_processes::{
    PauseEnvironment,
    Scope,
    end_dead_pause_processes,
};

/// What:
/// `use podman_lean::podman_real::{repository_of, run_program};` imports the question for the main checkout and the bounded run of a program.
/// Why:
/// `service-install` names the checkout in the unit and asks the user manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOf, runProgram } from './podman_real.ts';
/// ```
use podman_lean::podman_real::{
    repository_of,
    run_program,
};

/// What:
/// `use podman_lean::report_lines::summary_line;` imports the writer of a summary line.
/// Why:
/// The one-folder command prints what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { summaryLine } from './report_lines.ts';
/// ```
use podman_lean::report_lines::summary_line;

/// What:
/// `use podman_lean::service_units::{Install, install};` imports what the install is asked to do and the install itself.
/// Why:
/// `service-install` becomes one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { install, type Install } from './service_units.ts';
/// ```
use podman_lean::service_units::{
    Install,
    install,
};

/// What:
///     `Arguments` is the command line as a type.
///     `#[derive(Parser, Debug)]` writes the reader of it from the fields,
///     and the `///` text on a field is its help.
/// Why:
///     Help,
///     checks and the code that reads the options cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arguments = { dryRun: boolean; deadlineMinutes?: number; repository?: string; command?: Command };
/// ```
#[derive(Parser, Debug)]
#[command(
    name = "podman-lean",
    version,
    about = "Removes what Podman leaves behind after its age: stopped containers, working containers of ended builds, images and volumes nothing uses, and pause processes nobody needs.",
    long_about = "Removes what Podman leaves behind after its age: stopped containers, working containers of ended builds, images and volumes nothing uses, and pause processes nobody needs. It works as the account that starts it, never as root. An image with no name and the working container of an ended build go after a day; a named image, a volume and a stopped container (counted from its end) after seven days; an image or volume that the current sources of the repository name stays.",
    after_help = "Exit status: 0 the pass ran, also when it kept everything or another pass was running; 1 Podman could not be used, no repository was found, the clock record could not be read, or a listing or removal failed; 2 the arguments were refused. service-install: 0 the units are written and, without --no-enable, the timer is enabled; 1 they are not, or the user manager kept an older copy."
)]
struct Arguments {
    /// Remove nothing and end no process;
    /// name what a pass would remove.
    #[arg(long)]
    dry_run: bool,
    /// Start no removal after this many minutes (default 300).
    #[arg(long)]
    deadline_minutes: Option<u64>,
    /// A folder of the repository whose sources name the images and volumes to keep (default:
    /// the current folder).
    #[arg(long)]
    repository: Option<PathBuf>,
    /// A command other than the pass.
    #[command(subcommand)]
    command: Option<OtherCommand>,
}

/// What:
///     `OtherCommand` lists the commands besides the pass;
///     an `enum` is one of the listed kinds,
///     each with its fields.
/// Why:
///     A program that made a runtime folder ends that folder's pause process before deleting it,
///     and a person installs the hourly timer once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherCommand =
///   | { kind: 'end-pause-process'; runtimeFolder: string; dryRun: boolean }
///   | { kind: 'service-install'; noEnable: boolean; unitDirectory?: string };
/// ```
#[derive(Subcommand, Debug)]
enum OtherCommand {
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
    /// Write podman-lean.service and podman-lean.timer into the user's systemd folder and enable the timer,
    /// without reloading the user manager:
    /// one pass each hour.
    /// Give --repository before it,
    /// or start it in the repository.
    ServiceInstall {
        /// Write the units and enable and start nothing.
        #[arg(long)]
        no_enable: bool,
        /// Write the units here instead of ~/.config/systemd/user.
        #[arg(long)]
        unit_directory: Option<PathBuf>,
    },
}

/// What:
///     `install_the_timer` finds the main checkout,
///     the installed program and the unit folder,
///     runs the install and prints what it did.
///     `Option<PathBuf>` is a path or nothing.
/// Why:
///     The unit names all three whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installTheTimer(repository: string, noEnable: boolean, unitDirectory?: string): number
/// ```
fn install_the_timer(
    folder: &std::path::Path,
    no_enable: bool,
    unit_directory: Option<PathBuf>,
) -> ExitCode {
    // What: `match` takes the `Result` apart; `eprintln!` writes to standard error.
    // Why: without a checkout there is nothing to name in the unit.
    let repository: PathBuf = match repository_of(folder) {
        Ok(found) => found,
        Err(reason) => {
            eprintln!(
                "podman-lean: service-install: no repository was found at {}, so no unit was written; give --repository a folder of the repository whose sources name the images and volumes to keep ({reason})",
                folder.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let units: PathBuf = match unit_directory {
        Some(chosen) => chosen,
        None => match std::env::var_os("HOME") {
            Some(home) => PathBuf::from(home).join(".config/systemd/user"),
            None => {
                eprintln!(
                    "podman-lean: service-install: HOME is not set, so give --unit-directory"
                );
                return ExitCode::FAILURE;
            }
        },
    };
    let program: PathBuf = repository.join(".cache/chromapm-bin/podman-lean");
    let wanted: Install<'_> = Install {
        program: &program,
        repository: &repository,
        unit_directory: &units,
        enable: !no_enable,
    };
    match install(&wanted, run_program) {
        Ok(outcome) => {
            for line in outcome.lines {
                summary_line(&line);
            }
            if outcome.complete {
                return ExitCode::SUCCESS;
            }
            return ExitCode::FAILURE;
        }
        Err(reason) => {
            eprintln!("podman-lean: service-install: {reason}");
            return ExitCode::FAILURE;
        }
    }
}

/// What:
///     `main` reads the command line and runs what it asks;
///     `ExitCode` is the status the program ends with.
/// Why:
///     The program's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number>
/// ```
fn main() -> ExitCode {
    let arguments: Arguments = Arguments::parse();
    // What: `matches!` asks whether the value is of one kind, whatever its fields.
    // Why: an install that was asked to change nothing must not install.
    if matches!(arguments.command, Some(OtherCommand::ServiceInstall { .. }))
        && (arguments.dry_run || arguments.deadline_minutes.is_some())
    {
        eprintln!(
            "podman-lean: service-install takes neither --dry-run nor --deadline-minutes; --no-enable writes the units and starts nothing"
        );
        return ExitCode::from(2);
    }
    if let Some(OtherCommand::ServiceInstall {
        no_enable,
        unit_directory,
    }) = arguments.command
    {
        let folder: PathBuf = arguments
            .repository
            .unwrap_or_else(|| return PathBuf::from("."));
        return install_the_timer(&folder, no_enable, unit_directory);
    }
    if let Some(OtherCommand::EndPauseProcess {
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
        return ExitCode::SUCCESS;
    }
    let seconds: u64 = match arguments.deadline_minutes {
        Some(minutes) => minutes.saturating_mul(60),
        None => PASS_DEADLINE_SECONDS,
    };
    let pass: Pass = Pass {
        dry_run: arguments.dry_run,
        limit: Duration::from_secs(seconds),
        repository: arguments
            .repository
            .unwrap_or_else(|| return PathBuf::from(".")),
        state: state_directory(),
    };
    return ExitCode::from(run_pass(
        &pass,
        std::path::Path::new("podman"),
        &PauseEnvironment::real(),
        &mut summary_line,
    ));
}

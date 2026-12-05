//! What:
//! `mpm-shadow service-install`:
//! writes the two user unit files that start the cleanup pass when an install leaves the marker,
//! and,
//! unless asked not to,
//! asks the user manager to enable and start the path unit.
//! Why:
//! The owner chose on 2026-12-04 that a new command of the tool writes two unit files and enables the first
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass"),
//! and that the command "enables its unit without a reload of the manager,
//! and refuses with words where no user manager answers" (lines 8357 and 8358).
//! The container run of 2026-12-04 measured that `enable --now` reloads the manager while
//! `enable --no-reload` followed by `start` does not,
//! so the two calls below are the shape the record states
//! (`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`,
//! section "The enable call the build rests on").
//! Nothing here is a hard dependency on systemd:
//! a machine with no user manager gets a sentence and a non-zero status,
//! and its store is cleaned when a person runs the pass
//! (the owner's answer of 2026-12-02,
//! "where no user manager runs,
//! nothing cleans up (no hard dependency on systemd)").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-service-install-verb.ts
//! export function serviceInstallVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports `fs` from `std`,
/// the file-system module the two unit files are written through.
use std::fs;
/// Imports `Duration` from `std::time`,
/// the length of the bound this verb gives each ask of the manager.
use std::time::Duration;

/// Imports `ArgMatches` from `clap`,
/// the parsed command line this verb reads its two options from.
use clap::ArgMatches;
/// Imports the owning path type,
/// which is the shape a unit's path takes,
/// whose borrowed sibling is `Path`.
use std::path::PathBuf;

/// Imports `ToolchainError` from `super::super::error`,
/// the failure this verb refuses with.
use super::super::error::ToolchainError;
/// Imports the request a program is started with,
/// the runner that starts the real program,
/// and the answer's own question whether this verb ended the wait.
use super::super::runner::{
    ProcessRunner,
    RunOutcome,
    RunRequest,
    Runner,
};
/// Imports the environment view the unit folder is computed from,
/// and the scope whose store the units name.
use super::super::scope::{
    EnvMap,
    Scope,
    user_unit_directory,
};
/// Imports the two unit texts and their names,
/// the farm link the service's `ExecStart=` names,
/// and the marker the path unit watches.
use super::super::the_marker_an_install_leaves::marker_file;
/// Imports what this module uses from `super::super::the_units_that_start_the_pass`.
use super::super::the_units_that_start_the_pass::{
    PATH_UNIT_NAME,
    SERVICE_UNIT_NAME,
    exposure_link,
    path_unit_text,
    service_unit_text,
};
/// Imports the one error printer every verb answers with.
use super::what_every_verb_prints::report;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// How long one ask of the user manager may take before this command stops waiting and says so.
/// Why:
/// The repository's rule is that nothing waits without end (`AGENTS.md`),
/// and a machine whose manager is wedged would otherwise leave a person at a command that never returns.
/// Neither a measurement nor an owner decision stands beside the value:
/// no record of this repository timed `systemctl --user` answering an `enable` or a `start`,
/// and the container run of 2026-12-04 recorded the manager's own operations rather than the client's answer time.
/// What it gives up:
/// a manager that would have answered after a minute is reported as silent,
/// and the sentence a person reads says which call it was,
/// so the command can be run again once the manager answers.
/// The way not taken is no bound at all,
/// which the rule above forbids.
/// Its own control is the arm of /// `tests/the_marker_an_install_leaves_and_the_units_that_start_the_pass.rs`
/// whose stand-in `systemctl` answers non-zero,
/// which shows the refusal and not the bound:
/// no control here plants a manager that never answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOUND_ON_ASKING_THE_MANAGER = 60;
/// ```
const THE_BOUND_ON_ASKING_THE_MANAGER: Duration = Duration::from_secs(60);

/// What:
/// `pub(super) fn service_install_verb(matches: &ArgMatches, scope: &Scope, env: &EnvMap) -> i32` writes the two
/// unit files and,
/// unless `--no-enable` was given,
/// enables and starts the path unit.
/// Why:
/// This is the one command of the tool that makes anything start by itself,
/// and only because a person ran it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function serviceInstallVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
/// ```
pub(super) fn service_install_verb(
    matches: &ArgMatches,
    scope: &Scope,
    env: &EnvMap,
) -> i32 {
    let program: PathBuf = exposure_link(scope);
    // What: `program.is_file()` asks the file system whether the farm link resolves to a file now.
    // Why: a unit whose `ExecStart=` names nothing fails on every trigger, and the person who enabled it would learn
    //  of it from the journal alone; the refusal names the path and the command that puts it there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!statSync(program, { throwIfNoEntry: false })?.isFile()) throw new Error(`...`)
    // ```
    if !program.is_file() {
        return report(&ToolchainError::failure(format!(
            "{} is not there, so the unit would run nothing; run `mpm-shadow install` first, which links the \
             installed program into this scope's exposure folder",
            shown_in_a_sentence(&program)
        )));
    }
    let unit_directory: PathBuf = match matches.get_one::<String>("unit-directory") {
        Some(given) => PathBuf::from(given),
        None => user_unit_directory(env, &scope.home),
    };
    // What: `fs::create_dir_all(...)` makes the folder and every parent it lacks, and answers a `Result`.
    // Why: a fresh account has no `systemd/user` folder yet, and a write into a missing folder is the refusal below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(unitDirectory, { recursive: true })
    // ```
    if let Err(error) = fs::create_dir_all(&unit_directory) {
        return report(&ToolchainError::failure(format!(
            "cannot make the unit folder {}: {error}",
            shown_in_a_sentence(&unit_directory)
        )));
    }
    let path_unit: PathBuf = unit_directory.join(PATH_UNIT_NAME);
    let service_unit: PathBuf = unit_directory.join(SERVICE_UNIT_NAME);
    let marker: PathBuf = marker_file(scope);
    // What: both texts, built before either file is written, so a path no unit file can carry refuses with no file
    //  at all rather than with one of the pair written.
    // Why: the two files are one unit pair, and a pair with one member written for a path the other cannot carry is a
    //  state a person would have to clean up by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts = [pathUnitText(marker), serviceUnitText(scope, program)]   // throws before any write
    // ```
    let path_text: String = match path_unit_text(&marker) {
        Ok(built) => built,
        Err(error) => return report(&error),
    };
    let service_text: String = match service_unit_text(scope, &program) {
        Ok(built) => built,
        Err(error) => return report(&error),
    };
    for (file, text) in [
        (&path_unit, path_text),
        (&service_unit, service_text),
    ] {
        // What: `fs::write(...)` writes the whole text into the file, making it or replacing what it held.
        // Why: the unit is a document systemd reads, so the whole of it is written in one call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(file, text)
        // ```
        if let Err(error) = fs::write(file, text) {
            return report(&ToolchainError::failure(format!(
                "cannot write {}: {error}",
                shown_in_a_sentence(file)
            )));
        }
        crate::notices::report_line(&format!(
            "toolchain service-install: wrote {}",
            shown_in_a_sentence(file)
        ));
    }
    if matches.get_flag("no-enable") {
        crate::notices::report_line(&format!(
            "toolchain service-install: wrote the two units and enabled nothing (--no-enable); a person enables \
             {PATH_UNIT_NAME} with `systemctl --user enable {PATH_UNIT_NAME}`, and nothing starts the pass until then"
        ));
        return 0;
    }
    // What: the two calls the record states, in its own order:
    //  `enable --no-reload`, then `start`.
    // Why: `enable --now` reloads the manager, which the record's sentence rules out;
    //  the start is a call of its own so its refusal is the one this command reports
    //  (the container run of 2026-12-04, section "The enable call the build rests on").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls: string[][] = [['enable', '--no-reload', PATH_UNIT_NAME], ['start', PATH_UNIT_NAME]]
    // ```
    let calls: [&[&str]; 2] = [
        &["enable", "--no-reload", PATH_UNIT_NAME],
        &["start", PATH_UNIT_NAME],
    ];
    for arguments in calls {
        if let Err(error) = ask_the_manager(arguments) {
            return report(&error);
        }
    }
    crate::notices::report_line(&format!(
        "toolchain service-install: enabled {PATH_UNIT_NAME}: the manager starts one pass when an install leaves \
         {}, the pass removes that file first and then cleans, and an install that ends during a pass starts one \
         more when it ends",
        shown_in_a_sentence(&marker)
    ));
    return 0;
}

/// What:
/// `fn ask_the_manager(arguments: &[&str]) -> Result<RunOutcome, ToolchainError>` runs one `systemctl --user`
/// call under the bound and answers its outcome,
/// or the refusal naming the manager and its own words.
/// Why:
/// Both calls report the same way,
/// and a manager that refuses or never answers must give a person a sentence rather than a promise:
/// the record says the command "refuses with words where no user manager answers".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askTheManager(args: string[]): RunOutcome {
///   const request = new RunRequest('systemctl', ['--user', '--no-ask-password', ...args]).withDeadline(THE_BOUND_ON_ASKING_THE_MANAGER)
///   const outcome = ProcessRunner.run(request)
///   if (outcome.end.theDeadlineEndedIt()) throw new Error(`${request.line()} did not answer within ...`)
///   if (!outcome.succeeded()) throw new Error(`${request.line()} failed: ${outcome.failure_text()}`)
///   return outcome
/// }
/// ```
fn ask_the_manager(arguments: &[&str]) -> Result<RunOutcome, ToolchainError> {
    // What: the request names the client, the two flags every ask on this machine carries, and the call's own words.
    // Why: `--user` keeps the ask on the account's own manager and `--no-ask-password` keeps a request from opening a
    //  dialog on a desktop nobody is watching.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = new RunRequest('systemctl', ['--user', '--no-ask-password', ...args])
    // ```
    let mut words: Vec<&str> = vec!["--user", "--no-ask-password"];
    words.extend_from_slice(arguments);
    let request: RunRequest =
        RunRequest::new("systemctl", &words).with_deadline(THE_BOUND_ON_ASKING_THE_MANAGER);
    let outcome: RunOutcome = ProcessRunner.run(&request);
    // What: `outcome.end.the_deadline_ended_it()` says whether this command's own bound ended the wait.
    // Why: a program this command stopped gave no status, so its ending is reported as the bound's and not read as the
    //  manager's own refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.end.theDeadlineEndedIt()) throw new Error(`${request.line()} did not answer within ${seconds} s`)
    // ```
    if outcome.end.the_deadline_ended_it() {
        return Err(ToolchainError::failure(format!(
            "`{}` did not answer within {} s, so no user manager answered this command; nothing starts the pass on \
             this account until a user manager answers, and a person can run `mpm-shadow prune --toolchain` by hand \
             meanwhile",
            request.line(),
            THE_BOUND_ON_ASKING_THE_MANAGER.as_secs()
        )));
    }
    if !outcome.succeeded() {
        return Err(ToolchainError::failure(format!(
            "`{}` failed: {}; the two unit files are written, so a person can enable {PATH_UNIT_NAME} on a machine \
             whose user manager answers, and nothing cleans this store until one does",
            request.line(),
            outcome.failure_text()
        )));
    }
    return Ok(outcome);
}

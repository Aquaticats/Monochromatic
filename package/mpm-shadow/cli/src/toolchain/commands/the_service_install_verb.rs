//! What:
//! `chromapm setup`:
//! writes the two user unit files that start one store's cleanup pass when an install leaves the marker there,
//! removes what an earlier release of this program wrote at the names it used,
//! leaves anything a person wrote at those names where it is,
//! and,
//! unless asked not to,
//! asks the user manager to enable and start the path unit and then stops any watch such an earlier release left
//! running.
//! Why:
//! The owner chose on 2026-12-04 that a new command of the tool writes two unit files and enables the first
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `chromapm`'s cleanup pass"),
//! and that the command "enables its unit without a reload of the manager,
//! and refuses with words where no user manager answers" (lines 8357 and 8358).
//! The owner then chose on 2026-12-07 that each store gets a pair of its own,
//! whose name carries that store,
//! in the section "`chromapm`'s cleanup unit is one pair per store" of the same record,
//! so one store's install adds its pair beside the other store's.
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
//! // the-setup-verb.ts
//! export function serviceInstallVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports `ArgMatches` from `clap`,
/// the parsed command line this verb reads its two options from.
use clap::ArgMatches;
/// Imports `fs` from `std`,
/// the file-system module the two unit files are written through.
use std::fs;
/// Imports `PathBuf` from `std::path`,
/// an owned path a unit's file name is appended to;
/// its borrowed sibling `Path` is the shape the retirement's module takes,
/// because the verb itself builds and keeps every path it holds.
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
/// Imports the builder that spells a command with the scope of the run that prints it.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the two unit texts and their names,
/// the farm link the service's `ExecStart=` names,
/// and the marker the path unit watches.
use super::super::the_marker_an_install_leaves::marker_file;
/// Imports what this module uses from `super::super::the_units_that_start_the_pass`:
/// the two names this store's pair carries,
/// the two texts of this store's pair,
/// and the farm link the service's `ExecStart=` names.
use super::super::the_units_that_start_the_pass::{
    exposure_link,
    path_unit_name,
    path_unit_text,
    service_unit_name,
    service_unit_text,
};
/// Imports the retirement of what an earlier release of this program wrote at the names it used:
/// the function that judges and removes those names,
/// the function that builds the lines the install prints about them,
/// and the answer that keeps the watches whose enable link went.
use super::the_retirement_of_an_earlier_pair::{
    TheRetirement,
    retire_the_earlier_pairs,
    the_lines_of_a_retirement,
};
/// Imports the one error printer every verb answers with.
use super::what_every_verb_prints::report;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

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
    // What: the command that puts the farm's link where this scope's unit expects it:
    //  `chromapm install -g` for the machine-wide store and `chromapm install` for a checkout's.
    // Why: the machine-wide store's link is made by the machine-wide install and by no other, so a sentence that
    //  named the checkout's command sent a person back into the same refusal, or out of every checkout with exit 2
    //  (the second-pass read of `0.2.7-alpha.39`, M1); `the_command` is the one builder that spells the scope word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theInstall = theCommand(scope.kind, 'install', '')
    // ```
    let the_install: String = the_command(scope.kind, "install", "");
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
            "{} is not there, so the unit would run nothing; run `{the_install}` first, which links the installed \
             program into this scope's exposure folder",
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
    let path_unit_file_name: String = path_unit_name(scope);
    let service_unit_file_name: String = service_unit_name(scope);
    let path_unit: PathBuf = unit_directory.join(&path_unit_file_name);
    let service_unit: PathBuf = unit_directory.join(&service_unit_file_name);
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
    for (file, text) in [(&path_unit, path_text), (&service_unit, service_text)] {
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
            "chromapm setup: wrote {}",
            shown_in_a_sentence(file)
        ));
    }
    // What: what earlier releases of this program left in this folder,
    //  judged after this store's own pair stands on disk.
    // Why: the pair is written first,
    //  so an install whose removal fails still leaves this store's own pair on disk and enables nothing;
    //  and a file a person edited at one of those names is the person's,
    //  so the retirement never removes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retirement = retireTheEarlierPairs(unitDirectory, scope.kind)   // throws on a removal that failed
    // for (const line of theLinesOfARetirement(retirement, scope)) reportLine(line)
    // ```
    let retirement: TheRetirement = match retire_the_earlier_pairs(&unit_directory, scope.kind) {
        Ok(retirement) => retirement,
        Err(error) => return report(&error),
    };
    for line in &the_lines_of_a_retirement(&retirement, scope) {
        crate::notices::report_line(line);
    }
    if matches.get_flag("no-enable") {
        for name in retirement.the_watches_that_may_still_run() {
            crate::notices::report_line(&the_line_of_a_watch_no_enable_leaves(name));
        }
        crate::notices::report_line(&format!(
            "chromapm setup: wrote the two units and enabled nothing (--no-enable); a person enables \
             {path_unit_file_name} with `systemctl --user enable {path_unit_file_name}`, and nothing starts this \
             store's pass until then"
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
    // const calls: string[][] = [['enable', '--no-reload', pathUnitFileName], ['start', pathUnitFileName]]
    // ```
    let calls: [&[&str]; 2] = [
        &["enable", "--no-reload", path_unit_file_name.as_str()],
        &["start", path_unit_file_name.as_str()],
    ];
    for arguments in calls {
        if let Err(error) = ask_the_manager(arguments, &path_unit_file_name) {
            return report(&error);
        }
    }
    crate::notices::report_line(&format!(
        "chromapm setup: enabled {path_unit_file_name}: the manager starts one pass when an install \
         leaves {}, the pass removes that file first and then cleans, and an install that ends during a pass starts \
         one more when it ends",
        shown_in_a_sentence(&marker)
    ));
    // What: the watch each earlier release left running, stopped after this store's own pair is enabled.
    // Why: a manager keeps a loaded path unit watching until the unit stops,
    //  so a file this install removed also has to be ended in the manager or that watch keeps starting the earlier
    //  release's pass beside this store's;
    //  and the stop comes after the enable so no window is left in which nothing watches the marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of retirement.watchesThatMayStillRun) reportLine(stopOneWatch(name))
    // ```
    for name in retirement.the_watches_that_may_still_run() {
        crate::notices::report_line(&stop_one_watch(name));
    }
    return 0;
}

/// What:
/// `fn stop_one_watch(path_unit_file_name: &str) -> String` asks the user manager to stop one path unit an earlier
/// release left running,
/// and answers the line this command prints about it.
/// Why:
/// That unit's files and enable link are gone,
/// so a manager that keeps it loaded starts the earlier release's pass on every install;
/// the call is the same client and the same two flags as the enable,
/// and a refusal gives a person the sentence and the command that ends the watch by hand rather than refusing the
/// install,
/// because the store's own pair is already written and enabled and a manager whose record of the earlier unit has
/// gone answers exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopOneWatch(pathUnitFileName: string): string {
///   const request = new RunRequest('systemctl', ['--user', '--no-ask-password', 'stop', pathUnitFileName])
///   const outcome = ProcessRunner.run(request)
///   return outcome.succeeded() ? `stopped the watch an earlier release started as ${pathUnitFileName}` : `...failed: ${outcome.failureText()}`
/// }
/// ```
fn stop_one_watch(path_unit_file_name: &str) -> String {
    // What: the stop call, with the two flags every ask on this machine carries.
    // Why: `--user` keeps the ask on the account's own manager and `--no-ask-password` keeps a request from opening a
    //  dialog on a desktop nobody is watching.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = new RunRequest('systemctl', ['--user', '--no-ask-password', 'stop', pathUnitFileName])
    // ```
    let request: RunRequest = RunRequest::new(
        "systemctl",
        &["--user", "--no-ask-password", "stop", path_unit_file_name],
    );
    let outcome: RunOutcome = ProcessRunner.run(&request);
    if !outcome.succeeded() {
        // What: the line for a stop the manager refused, naming the command a person runs by hand.
        // Why: the install is finished either way, and a person reading it learns what may still run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `chromapm setup: the watch an earlier release started as ${pathUnitFileName} may still run, because \`${request.line()}\` failed: ${outcome.failureText()}; a person ends it with \`systemctl --user stop ${pathUnitFileName}\``
        // ```
        return format!(
            "chromapm setup: the watch an earlier release started as {path_unit_file_name} may still run, because \
             `{}` failed: {}; a person ends it with `systemctl --user stop {path_unit_file_name}`",
            request.line(),
            outcome.failure_text()
        );
    }
    // What: the line for a stop the manager answered.
    // Why: a person learns that one path unit watches this store's marker again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `chromapm setup: stopped the watch an earlier release started as ${pathUnitFileName}`
    // ```
    return format!(
        "chromapm setup: stopped the watch an earlier release started as {path_unit_file_name}, so one path unit \
         watches this store's marker"
    );
}

/// What:
/// `fn the_line_of_a_watch_no_enable_leaves(path_unit_file_name: &str) -> String` answers the line a `--no-enable`
/// run prints about a watch an earlier release left running.
/// Why:
/// That run asked the manager nothing and promised the same,
/// so this tool cannot end the watch itself and the only honest answer names the command that does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineOfAWatchNoEnableLeaves = (pathUnitFileName: string): string => `...nothing here asked the manager...`
/// ```
fn the_line_of_a_watch_no_enable_leaves(path_unit_file_name: &str) -> String {
    // What: the sentence, naming the unit and the command that ends it.
    // Why: a person who asked for no manager calls is the one who decides whether that watch stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `chromapm setup: nothing here asked the manager, so a watch an earlier release started as ${pathUnitFileName} may still run; \`systemctl --user stop ${pathUnitFileName}\` ends it`
    // ```
    return format!(
        "chromapm setup: nothing here asked the manager, so a watch an earlier release started as \
         {path_unit_file_name} may still run; `systemctl --user stop {path_unit_file_name}` ends it"
    );
}

/// What:
/// `fn ask_the_manager(arguments: &[&str], path_unit_file_name: &str) -> Result<RunOutcome, ToolchainError>` runs one
/// `systemctl --user` call and answers its outcome,
/// or the refusal naming the manager and its own words.
/// Why:
/// Both calls report the same way,
/// and a manager that refuses or never answers must give a person a sentence rather than a promise:
/// the record says the command "refuses with words where no user manager answers".
/// The sentence names the path unit this run wrote,
/// so the person knows which of the account's units to enable on a machine whose manager answers.
/// This function types no number for the wait,
/// because the client ends it by itself in every state a container run /// of 2026-12-05 measured:
/// with the manager answering,
/// `enable --no-reload` took 0.006 to 0.009 s and `start` 0.006 to 0.009 s
/// (five rounds of each,
/// ten calls);
/// with no user manager at all,
/// each call ended in 0.004 to 0.005 s with status 1 and "Failed to connect to user scope bus via local transport:
/// Connection refused";
/// and with the manager frozen by `SIGSTOP`,
/// each call ended by itself after 90.096 s and 90.087 s with status 1 and /// "Transport endpoint is not connected".
/// A manager that does not answer therefore costs a person a wait of about a minute and a half and then a sentence,
/// and nothing of this tool has to end it.
/// Which wait that is belongs to the client:
/// `sd_bus_set_method_call_timeout(3)` gives a method call "a predefined method call timeout of 25 seconds" when
/// nothing else sets one,
/// and the same frozen manager ended a call after 90.080 s with `SYSTEMD_BUS_TIMEOUT=3` typed in,
/// so the end measured here is not that method timeout;
/// this round did not establish which wait the client uses,
/// and this tool types no figure for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askTheManager(args: string[]): RunOutcome {
///   const request = new RunRequest('systemctl', ['--user', '--no-ask-password', ...args])   // no deadline: the client ends it
///   const outcome = ProcessRunner.run(request)
///   if (!outcome.succeeded()) throw new Error(`${request.line()} failed: ${outcome.failure_text()}`)
///   return outcome
/// }
/// ```
fn ask_the_manager(
    arguments: &[&str],
    path_unit_file_name: &str,
) -> Result<RunOutcome, ToolchainError> {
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
    // What: the request, with no deadline of this tool's own.
    // Why: the client ends the wait by itself in every state measured, so a deadline here would only cut short a
    //  manager that was about to answer, and the figure it typed would be this tool's and not the client's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = new RunRequest('systemctl', ['--user', '--no-ask-password', ...args])   // no deadline
    // ```
    let request: RunRequest = RunRequest::new("systemctl", &words);
    let outcome: RunOutcome = ProcessRunner.run(&request);
    if !outcome.succeeded() {
        return Err(ToolchainError::failure(format!(
            "`{}` failed: {}; the two unit files are written, so a person can enable {path_unit_file_name} on a \
             machine whose user manager answers, and nothing cleans this store until one does",
            request.line(),
            outcome.failure_text()
        )));
    }
    return Ok(outcome);
}

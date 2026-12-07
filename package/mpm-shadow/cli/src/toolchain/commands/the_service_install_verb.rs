//! What:
//! `mpm-shadow service-install`:
//! writes the two user unit files that start one store's cleanup pass when an install leaves the marker there,
//! removes the pair an earlier release wrote at names carrying no store word,
//! and,
//! unless asked not to,
//! asks the user manager to enable and start the path unit.
//! Why:
//! The owner chose on 2026-12-04 that a new command of the tool writes two unit files and enables the first
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass"),
//! and that the command "enables its unit without a reload of the manager,
//! and refuses with words where no user manager answers" (lines 8357 and 8358).
//! The owner then chose on 2026-12-07 that each store gets a pair of its own,
//! whose name carries that store,
//! in the section "`mpm-shadow`'s cleanup unit is one pair per store" of the same record,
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
//! // the-service-install-verb.ts
//! export function serviceInstallVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports `ArgMatches` from `clap`,
/// the parsed command line this verb reads its two options from.
use clap::ArgMatches;
/// Imports `fs` from `std`,
/// the file-system module the two unit files are written and an earlier release's pair is removed through.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// the closed set of the system's own reasons a call failed,
/// whose sibling `std::io::Error` carries one of them beside the system's words.
use std::io::ErrorKind;
/// Imports the two path types:
/// `PathBuf` is an owned path a unit's file name is appended to,
/// and `Path` is the borrowed shape a removal takes.
use std::path::{
    Path,
    PathBuf,
};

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
/// Imports what this module uses from `super::super::the_units_that_start_the_pass`:
/// the two names this store's pair carries,
/// the two names an earlier release wrote,
/// the two texts,
/// and the farm link the service's `ExecStart=` names.
use super::super::the_units_that_start_the_pass::{
    THE_EARLIER_PATH_UNIT_NAME,
    THE_EARLIER_SERVICE_UNIT_NAME,
    exposure_link,
    path_unit_name,
    path_unit_text,
    service_unit_name,
    service_unit_text,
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
            "toolchain service-install: wrote {}",
            shown_in_a_sentence(file)
        ));
    }
    // What: the files an earlier release left for one store at names carrying no store word, removed after this
    //  store's own pair stands on disk.
    // Why: the pair is written first, so an install whose removal fails leaves two pairs rather than none,
    //  and the owner's answer of 2026-12-07 makes this command the one that retires the earlier names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retired: string[] = retireTheEarlierPair(unitDirectory)
    // for (const file of retired) reportLine(`removed ${file}, ...`)
    // ```
    let retired: Vec<PathBuf> = match retire_the_earlier_pair(&unit_directory) {
        Ok(removed) => removed,
        Err(error) => return report(&error),
    };
    for file in &retired {
        crate::notices::report_line(&format!(
            "toolchain service-install: removed {}, left by an earlier release's pair, whose two names carried no \
             store word",
            shown_in_a_sentence(file)
        ));
    }
    if matches.get_flag("no-enable") {
        crate::notices::report_line(&format!(
            "toolchain service-install: wrote the two units and enabled nothing (--no-enable); a person enables \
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
        "toolchain service-install: enabled {path_unit_file_name}: the manager starts one pass when an install \
         leaves {}, the pass removes that file first and then cleans, and an install that ends during a pass starts \
         one more when it ends",
        shown_in_a_sentence(&marker)
    ));
    return 0;
}

/// What:
/// `fn retire_the_earlier_pair(unit_directory: &Path) -> Result<Vec<PathBuf>, ToolchainError>` removes what an
/// earlier release of this tool left for one store at names carrying no store word:
/// the enable link a manager made for its path unit,
/// and the path and service files themselves.
/// It answers the paths it removed,
/// in the order it removed them.
/// Why:
/// The owner's answer of 2026-12-07 gives each store a pair whose name carries its store,
/// so an account that ran an earlier release holds the earlier pair beside the new one until it goes,
/// and nothing else of this tool ever names those two files again.
/// The enable link goes first:
/// a manager that reloads between the two removals then finds no unit to enable rather than a link to a file that is
/// gone.
/// `Vec<PathBuf>` is an owning list of owned paths,
/// its borrowed sibling `&[PathBuf]` needing a lifetime this caller does not have,
/// because the paths are built here and read once the folder was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireTheEarlierPair(unitDirectory: string): string[] {
///   const files = [join(unitDirectory, 'default.target.wants', THE_EARLIER_PATH_UNIT_NAME), join(unitDirectory, THE_EARLIER_PATH_UNIT_NAME), join(unitDirectory, THE_EARLIER_SERVICE_UNIT_NAME)]
///   return files.flatMap((file) => { try { unlinkSync(file); return [file] } catch (error) { if (error.code === 'ENOENT') return []; throw error } })
/// }
/// ```
fn retire_the_earlier_pair(unit_directory: &Path) -> Result<Vec<PathBuf>, ToolchainError> {
    // What: the enable link a manager made for the earlier path unit, then the two files of the earlier pair.
    // Why: `enable` links a unit into the wants folder of the target its `[Install]` section names,
    //  and `WantedBy=default.target` is the one target either release's path unit names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = [enabledLink, earlierPathUnit, earlierServiceUnit]
    // ```
    let files: [PathBuf; 3] = [
        unit_directory
            .join("default.target.wants")
            .join(THE_EARLIER_PATH_UNIT_NAME),
        unit_directory.join(THE_EARLIER_PATH_UNIT_NAME),
        unit_directory.join(THE_EARLIER_SERVICE_UNIT_NAME),
    ];
    // What: the paths this call removed, in the order it removed them.
    // Why: the caller says one line about each, and a removal it found nothing at is no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: string[] = []
    // ```
    let mut removed: Vec<PathBuf> = Vec::new();
    for file in files {
        // What: `fs::remove_file(...)` asks the kernel to unlink the name and answers a `Result`.
        // Why: one call is the whole of the removal, and its failure is the sentence below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = unlinkSync(file)
        // ```
        let outcome = fs::remove_file(&file);
        // What: what the removal answered, read in three arms: it went, it was not there, or it could not go.
        // Why: an account that never ran an earlier release has nothing at these names, which is no failure,
        //  while a name that could not be removed leaves a pair beside the store's own and is the sentence below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.ok) removed.push(file)
        // else if (outcome.code === 'ENOENT') continue
        // else throw new Error(`cannot remove ${file}: ${outcome.message}`)
        // ```
        match outcome {
            // What: the name went, so the caller says one line about it.
            // Why: a person reads which files of an earlier release this install retired.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'removed': removed.push(file)
            // ```
            Ok(()) => removed.push(file),
            // What: the name was not there, which is the state of an account that ran no earlier release.
            // Why: nothing to remove is nothing to say, and not a failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ENOENT': continue
            // ```
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            // What: the name is there and could not be removed, so the whole install refuses and ends 1.
            // Why: a person learns which path stayed and the kernel's own words for it, and the pair this install
            //  wrote stays for the store it named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: throw new Error(`cannot remove ${file}, so this install leaves an earlier release's pair beside the store's own: ${error}`)
            // ```
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot remove {}, so this install leaves an earlier release's pair beside the store's own: \
                     {error}",
                    shown_in_a_sentence(&file)
                )));
            }
        }
    }
    // What: the list of paths this call removed, which is the install's report of the retirement.
    // Why: the caller prints one line per path rather than this function printing its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return removed
    // ```
    return Ok(removed);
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

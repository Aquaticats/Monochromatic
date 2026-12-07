//! What:
//! `mpm-shadow service-install`:
//! writes the two user unit files that start one store's cleanup pass when an install leaves the marker there,
//! removes what an earlier release wrote at names carrying no store word,
//! leaves anything else standing at those names where it is,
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
    path_unit_text_from_its_setting,
    service_unit_name,
    service_unit_text,
    service_unit_text_from_its_settings,
};
/// Imports the one error printer every verb answers with.
use super::what_every_verb_prints::report;

/// Imports the builder that spells a command with the scope of the run that prints it.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the reader that turns a path a unit setting wrote back into the path it names.
use super::super::the_unit_grammar_a_path_goes_into::the_path_a_single_value_spells;
/// Imports which of the two stores a run works in,
/// whose other value is the store an earlier release's pair may have watched instead.
use super::super::scope::ScopeKind;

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
    //  `mpm-shadow install -g` for the machine-wide store and `mpm-shadow install` for a checkout's.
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
            "toolchain service-install: wrote {}",
            shown_in_a_sentence(file)
        ));
    }
    // What: what an earlier release left for one store at names carrying no store word, judged after this store's
    //  own pair stands on disk: a name holding exactly that release's own text is removed, and a name holding anything
    //  else stays where it is.
    // Why: the pair is written first, so an install whose removal fails still leaves this store's own pair on disk and
    //  enables nothing; and a file a person edited at one of those names is the person's, so the retirement never
    //  removes it. The retirement is this package's own design: the owner's answer of 2026-12-07 gives each store a
    //  pair whose name carries its store and says nothing about the pair an earlier release wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retirement = retireTheEarlierPair(unitDirectory)
    // for (const removal of retirement.removed) reportLine(theLineOfARemoval(removal, scope))
    // for (const [file, why] of retirement.kept) reportLine(`left ${file} where it is, because ${why}`)
    // ```
    let retirement: TheRetirement = match retire_the_earlier_pair(&unit_directory) {
        Ok(retirement) => retirement,
        Err(error) => return report(&error),
    };
    for removal in &retirement.removed {
        crate::notices::report_line(&the_line_of_a_removal(removal, scope));
    }
    for (file, why) in &retirement.kept {
        crate::notices::report_line(&format!(
            "toolchain service-install: left {} where it is, because {why}; nothing this tool did not write at that \
             name is removed",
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
/// What:
/// What stands at one of the three names an earlier release wrote.
/// Why:
/// The retirement answers three things per name,
/// and all three are told before anything is removed so that the enable link and the pair can be judged together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AName =
///   | { kind: 'nothing-there' }
///   | { kind: 'ours'; watched?: string }
///   | { kind: 'theirs'; why: string }
/// ```
enum AName {
    /// Nothing stands at this name,
    /// which is the state of an account that ran no earlier release.
    NothingThere,
    /// The name holds exactly what an earlier release wrote at it,
    /// beside the store the earlier path unit watched when the name is that path unit.
    /// `Some(store)` is the sibling of `None` here:
    /// of the three names only the path unit records a store, in its `PathExists=` line.
    Ours(Option<PathBuf>),
    /// The name holds something else,
    /// which stays where it is,
    /// with the reason the install's report gives for leaving it.
    Theirs(String),
}

/// What:
/// The name this install removed,
/// beside the store the earlier path unit watched when the removed name is that path unit.
/// Why:
/// The path unit's own `PathExists=` is the only place the earlier pair recorded whose marker it watched,
/// and the line this name prints is the only place a person is told which store lost its unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRemoval = { path: string; watched: string | undefined }
/// ```
struct TheRemoval {
    /// The path this install removed.
    path: PathBuf,
    /// The store the earlier path unit watched, when this name is that path unit.
    /// `None` is the sibling of `Some` here: neither the enable link nor the service records a store.
    watched: Option<PathBuf>,
}

/// What:
/// What the retirement of an earlier release's pair answers:
/// the names it removed and the names it left where they are.
/// Why:
/// The install prints one line per name either way,
/// and a person reading its output has to learn both what went and what stayed.
/// `Vec<PathBuf>` and `Vec<(PathBuf, String)>` are owning lists here, and their borrowed siblings `&[PathBuf]` and
/// `&[(PathBuf, String)]` would need a lifetime the caller does not have, because these are built here and read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRetirement = { removed: TheRemoval[]; kept: [string, string][] }
/// ```
struct TheRetirement {
    /// The names this install removed, in the order it removed them.
    removed: Vec<TheRemoval>,
    /// The names it left where they are, each beside the reason it stayed.
    kept: Vec<(PathBuf, String)>,
}

/// What:
/// `fn retire_the_earlier_pair(unit_directory: &Path) -> Result<TheRetirement, ToolchainError>` judges
/// the three names an earlier release of this tool wrote for one store,
/// removes the ones that hold exactly that release's own writing,
/// and answers what it removed and what it left where it was.
/// Why:
/// The owner's answer of 2026-12-07 gives each store a pair whose name carries its store,
/// so an account that ran an earlier release holds the earlier pair standing beside the new one until it goes;
/// the retirement itself is this package's own design, which that answer neither states nor forbids.
/// A name is judged by comparing its bytes with the text this build's own writer makes of the values the file itself
/// spells,
/// so a file a person edited, a link into a dotfiles folder and a folder standing at the name all stay,
/// and each is named in the install's report with the reason it stayed.
/// The three names go together or not at all,
/// because a path unit and its service are one unit, so a person who edited either of them keeps both and the link.
/// The enable link is removed first when all three go:
/// a manager that reloads between the removals then finds no unit to enable rather than a link to a file that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireTheEarlierPair(unitDirectory: string): TheRetirement {
///   const link = judgeTheEnableLink(join(unitDirectory, 'default.target.wants', THE_EARLIER_PATH_UNIT_NAME))
///   const pathUnit = judgeThePathUnit(join(unitDirectory, THE_EARLIER_PATH_UNIT_NAME))
///   const service = judgeTheService(join(unitDirectory, THE_EARLIER_SERVICE_UNIT_NAME))
///   const pairStays = pathUnit.kind === 'theirs' || service.kind === 'theirs'
///   // unlink each name that is 'ours', in the order link, pathUnit, service, only when the pair does not stay
/// }
/// ```
fn retire_the_earlier_pair(unit_directory: &Path) -> Result<TheRetirement, ToolchainError> {
    // What: the enable link a manager made for the earlier path unit, and the two files of the earlier pair.
    // Why: `enable` links a unit into the wants folder of the target its `[Install]` section names,
    //  and `WantedBy=default.target` is the one target either release's path unit names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [enabledLink, earlierPathUnit, earlierServiceUnit] = [join(unitDirectory, 'default.target.wants', THE_EARLIER_PATH_UNIT_NAME), join(unitDirectory, THE_EARLIER_PATH_UNIT_NAME), join(unitDirectory, THE_EARLIER_SERVICE_UNIT_NAME)]
    // ```
    let enabled_link: PathBuf = unit_directory
        .join("default.target.wants")
        .join(THE_EARLIER_PATH_UNIT_NAME);
    let path_unit: PathBuf = unit_directory.join(THE_EARLIER_PATH_UNIT_NAME);
    let service_unit: PathBuf = unit_directory.join(THE_EARLIER_SERVICE_UNIT_NAME);
    // What: what stands at each of the three names, judged before anything is removed.
    // Why: the link is judged against the path unit's own name and the pair is judged as one unit, so all three answers
    //  have to be known before the first removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = theEarlierEnableLink(enabledLink)
    // const pathUnit = theEarlierPathUnit(earlierPathUnit)
    // const service = theEarlierServiceUnit(earlierServiceUnit)
    // ```
    let link_judged: AName = what_an_earlier_release_wrote_at_the_enable_link(&enabled_link)?;
    let path_unit_judged: AName = what_an_earlier_release_wrote_at_the_path_unit(&path_unit)?;
    let service_judged: AName = what_an_earlier_release_wrote_at_the_service_unit(&service_unit)?;
    // What: whether a file a person wrote at one of the two names keeps the whole pair where it is.
    // Why: the path unit and its service are one unit, so a pair with one of the person's files in it keeps the other
    //  file and the link as well rather than leaving half of it behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePairStays = pathUnit.kind === 'theirs' || service.kind === 'theirs'
    // ```
    let the_pair_stays: bool =
        matches!(&path_unit_judged, AName::Theirs(_)) || matches!(&service_judged, AName::Theirs(_));
    // What: the store the earlier path unit watched, when this build's own writer made that file.
    // Why: the install's line for that name says which store lost the pair, and `clone` keeps the answer here after the
    //  judgement below is consumed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = pathUnit.kind === 'ours' ? pathUnit.watched : undefined
    // ```
    let watched: Option<PathBuf> = match &path_unit_judged {
        AName::Ours(store) => store.clone(),
        AName::NothingThere | AName::Theirs(_) => None,
    };
    // What: the names that hold exactly what an earlier release wrote at them.
    // Why: a name holding anything else is the reason the pair stays, and these three tell which of them to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [theLinkIsOurs, thePathUnitIsOurs, theServiceIsOurs] = [link, pathUnit, service].map((one) => one.kind === 'ours')
    // ```
    let the_link_is_ours: bool = matches!(&link_judged, AName::Ours(_));
    let the_path_unit_is_ours: bool = matches!(&path_unit_judged, AName::Ours(_));
    let the_service_is_ours: bool = matches!(&service_judged, AName::Ours(_));
    // What: the names that stay, each beside the reason the install's report gives.
    // Why: a person reads which of the three names this install left and why it left that one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: [string, string][] = []
    // ```
    let mut kept: Vec<(PathBuf, String)> = Vec::new();
    for (file, judged) in [
        (&enabled_link, &link_judged),
        (&path_unit, &path_unit_judged),
        (&service_unit, &service_judged),
    ] {
        // What: the reason this name gives, when a person's file stands at it.
        // Why: that reason is the whole of what a person needs to know about the name, and the pair coupling below
        //  has a reason of its own for the names that are this tool's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judged.kind === 'theirs') kept.push([file, judged.why])
        // ```
        if let AName::Theirs(why) = judged {
            kept.push((file.clone(), why.clone()));
        }
    }
    if the_pair_stays {
        // What: this tool's own files of the pair, kept because the other file of it stayed.
        // Why: removing them would leave the person's file as half a unit, which no manager can start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (thePathUnitIsOurs) kept.push([earlierPathUnit, 'the other file of its pair stayed'])
        // if (theServiceIsOurs) kept.push([earlierServiceUnit, 'the other file of its pair stayed'])
        // if (theLinkIsOurs) kept.push([enabledLink, 'the path unit it enables stayed'])
        // ```
        if the_path_unit_is_ours {
            kept.push((
                path_unit.clone(),
                String::from("the other file of its pair stayed"),
            ));
        }
        if the_service_is_ours {
            kept.push((
                service_unit.clone(),
                String::from("the other file of its pair stayed"),
            ));
        }
        if the_link_is_ours {
            kept.push((
                enabled_link.clone(),
                String::from("the path unit it enables stayed"),
            ));
        }
    }
    // What: the paths this call removes, in the order it removes them.
    // Why: the enable link goes first, so a manager that reloads after it finds no link to a file that is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toRemove: string[] = []
    // if (!thePairStays) { if (theLinkIsOurs) toRemove.push(enabledLink); if (thePathUnitIsOurs) toRemove.push(earlierPathUnit); if (theServiceIsOurs) toRemove.push(earlierServiceUnit) }
    // ```
    let mut to_remove: Vec<PathBuf> = Vec::new();
    if !the_pair_stays {
        if the_link_is_ours {
            to_remove.push(enabled_link.clone());
        }
        if the_path_unit_is_ours {
            to_remove.push(path_unit.clone());
        }
        if the_service_is_ours {
            to_remove.push(service_unit.clone());
        }
    }
    // What: the names this call removed, in the order it removed them.
    // Why: the caller says one line about each, and a removal it found nothing at is no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: TheRemoval[] = []
    // ```
    let mut removed: Vec<TheRemoval> = Vec::new();
    for file in to_remove {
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
            Ok(()) => {
                // What: whether the name that went is the earlier path unit, whose line carries the store it watched.
                // Why: only that one of the three recorded a store, and the sentence about the store belongs on it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const isThePathUnit = file === earlierPathUnit
                // ```
                let it_is_the_path_unit: bool = file == path_unit;
                // What: the removal, with the store when this name is the path unit.
                // Why: the caller's line for this name is the only place a person learns which store lost the pair.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // removed.push({ path: file, watched: isThePathUnit ? watched : undefined })
                // ```
                removed.push(TheRemoval {
                    path: file,
                    watched: if it_is_the_path_unit { watched.clone() } else { None },
                });
            }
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
    // What: the removals and the names that stayed, which is the install's report of the retirement.
    // Why: the caller prints one line per name rather than this function printing its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { removed, kept }
    // ```
    return Ok(TheRetirement { removed, kept });
}

/// What:
/// `fn what_is_at(file: &Path) -> Result<Option<fs::Metadata>, ToolchainError>` asks the file system what stands at
/// `file` without following a link there.
/// Why:
/// A link and a folder are told apart from the file an earlier release wrote before anything is read,
/// a name that is not there is no failure,
/// and a system that cannot answer is a state this install has to refuse rather than read as "nothing there".
/// `fs::Metadata` is the sibling of no other type here, and `Option` is the sibling of a bare `Metadata`:
/// `None` is the answer for a name that is not there, which is not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatIsAt(file: string): Stats | undefined { try { return lstatSync(file) } catch (error) { if (error.code === 'ENOENT') return undefined; throw error } }
/// ```
fn what_is_at(file: &Path) -> Result<Option<fs::Metadata>, ToolchainError> {
    // What: `fs::symlink_metadata(...)` asks for the entry itself rather than what a link points at.
    // Why: `fs::metadata` would answer for a link's target and hide the link, which is exactly the case a person's
    //  file is in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = lstatSync(file)
    // ```
    let answer = fs::symlink_metadata(file);
    return match answer {
        // What: the entry is there, so the caller reads its type.
        // Why: this is the only state in which anything can be judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stats
        // ```
        Ok(metadata) => Ok(Some(metadata)),
        // What: the name is not there, which is the account that ran no earlier release.
        // Why: nothing stands at that name, so there is nothing to remove and nothing to say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined
        // ```
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        // What: the system would not say what stands there, so the whole install refuses and ends 1.
        // Why: a name this run cannot read is no evidence that it holds this tool's file, and removing it would be the
        //  removal a person's file never gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`cannot read what stands at ${file}, so this install cannot tell an earlier release's file from a person's: ${error}`)
        // ```
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot read what stands at {}, so this install cannot tell an earlier release's file from a person's: \
             {error}",
            shown_in_a_sentence(file)
        ))),
    };
}

/// What:
/// `fn the_one_setting_in<'a>(setting: &str, text: &'a str) -> Option<&'a str>` answers the value of the one line of
/// `text` that starts with `setting`,
/// or nothing when no line or more than one line starts with it.
/// Why:
/// A unit file carries a setting once,
/// so a second line with the same name is one an earlier release never wrote,
/// and a text with two of them is no file this tool may remove.
/// `&'a str` borrows the value out of the text the caller still owns, and its owning sibling `String` would copy a text
/// that is read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOneSettingIn(setting: string, text: string): string | undefined { const lines = text.split('\n').filter((line) => line.startsWith(setting)); return lines.length === 1 ? lines[0].slice(setting.length) : undefined }
/// ```
fn the_one_setting_in<'a>(
    setting: &str,
    text: &'a str,
) -> Option<&'a str> {
    // What: the value this call has found so far, which stays `None` until one line carries the setting.
    // Why: a second line with the same setting has to answer "no single value" rather than the first or the last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: string | undefined
    // ```
    let mut found: Option<&str> = None;
    for line in text.lines() {
        // What: the line's value without the setting's own name, when the line carries that name.
        // Why: a line that does not start with the setting is no line of it and is skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = line.startsWith(setting) ? line.slice(setting.length) : undefined
        // ```
        let Some(value) = line.strip_prefix(setting) else {
            continue;
        };
        if found.is_some() {
            return None;
        }
        found = Some(value);
    }
    // What: the one value, or nothing when no line carried the setting.
    // Why: the caller compares a text built from this value, so a text with none cannot be that text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found
    // ```
    return found;
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_path_unit(file: &Path) -> Result<AName, ToolchainError>` judges the name
/// an earlier release wrote its path unit at,
/// and answers the store that unit watched when the file is exactly that release's writing.
/// Why:
/// The `PathExists=` line is the whole of what the earlier pair recorded about the store it served,
/// so a file whose bytes are the text this build's writer makes of that line's own value is that release's,
/// and anything else standing at the name is somebody else's and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtThePathUnit(file: string): AName { const text = ours(file); if (text === undefined) return { kind: 'nothing-there' }; if (text.kind === 'theirs') return text; const marker = theOneSettingIn('PathExists=', text.text); if (marker === undefined || pathUnitTextFromItsSetting(marker) !== text.text) return { kind: 'theirs', why: 'its lines are not the ones an earlier release wrote' }; return { kind: 'ours', watched: dirname(thePathASingleValueSpells(marker)) } }
/// ```
fn what_an_earlier_release_wrote_at_the_path_unit(
    file: &Path,
) -> Result<AName, ToolchainError> {
    // What: the file's text, when a person's file does not stand at the name.
    // Why: the two ways a name can hold something that is not this tool's writing are answered once, here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = theTextOfAFileThisToolWrote(file)
    // ```
    let text: String = match the_text_of_a_file_this_tool_wrote(file)? {
        TheTextOfAName::NothingThere => return Ok(AName::NothingThere),
        TheTextOfAName::Theirs(why) => return Ok(AName::Theirs(why)),
        TheTextOfAName::Text(text) => text,
    };
    // What: the one `PathExists=` value the file spells, or the reason its lines are not an earlier release's.
    // Why: the path unit's whole subject is that one setting, so a file with none or with two is no path unit this
    //  tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = theOneSettingIn('PathExists=', text)
    // ```
    let Some(written_marker) = the_one_setting_in("PathExists=", &text) else {
        return Ok(AName::Theirs(String::from(
            "it does not carry exactly one `PathExists=` line",
        )));
    };
    // What: whether the file's bytes are the text this build's writer makes of that value.
    // Why: a line a person added, removed or changed makes the two differ, and that difference is the whole test of
    //  whose file this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pathUnitTextFromItsSetting(marker) !== text) return { kind: 'theirs', why: 'its lines are not the ones an earlier release wrote at that name' }
    // ```
    if path_unit_text_from_its_setting(written_marker) != text {
        return Ok(AName::Theirs(String::from(
            "its lines are not the ones an earlier release wrote at that name",
        )));
    }
    // What: the marker's path as the setting spells it, read back through the writer's own escaping.
    // Why: the store is that path's folder, and a path holding a percent sign is spelled with two of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = thePathASingleValueSpells(writtenMarker)
    // ```
    let marker: PathBuf = PathBuf::from(the_path_a_single_value_spells(written_marker));
    // What: the folder the marker sits in, which is the store the earlier path unit watched.
    // Why: the install's line says which store lost the pair, and the marker's folder is that store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const store = dirname(marker)
    // ```
    let store: PathBuf = match marker.parent() {
        Some(store) => store.to_path_buf(),
        None => {
            return Ok(AName::Theirs(String::from(
                "its `PathExists=` names no folder",
            )));
        }
    };
    // What: this tool's own path unit, beside the store it watched.
    // Why: `Some(store)` is the value the report needs and no other name of the three has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'ours', watched: store }
    // ```
    return Ok(AName::Ours(Some(store)));
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_service_unit(file: &Path) -> Result<AName, ToolchainError>` judges the
/// name an earlier release wrote its one-shot service at.
/// Why:
/// The service's `ExecStart=` line and its optional `WorkingDirectory=` line are the two values the earlier pair's
/// store and command were written into,
/// so a file whose bytes are the text this build's writer makes of them is that release's,
/// and anything else standing at the name is somebody else's and stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtTheServiceUnit(file: string): AName { const text = ours(file); if (text === undefined) return { kind: 'nothing-there' }; if (text.kind === 'theirs') return text; const command = theOneSettingIn('ExecStart=', text.text); const directory = theOneSettingIn('WorkingDirectory=', text.text); if (command === undefined) return { kind: 'theirs', why: 'it does not carry exactly one `ExecStart=` line' }; return serviceUnitTextFromItsSettings(directory, command) === text.text ? { kind: 'ours' } : { kind: 'theirs', why: 'its lines are not the ones an earlier release wrote at that name' } }
/// ```
fn what_an_earlier_release_wrote_at_the_service_unit(
    file: &Path,
) -> Result<AName, ToolchainError> {
    // What: the file's text, when a person's file does not stand at the name.
    // Why: the same two answers the path unit's judgement gives come first here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = theTextOfAFileThisToolWrote(file)
    // ```
    let text: String = match the_text_of_a_file_this_tool_wrote(file)? {
        TheTextOfAName::NothingThere => return Ok(AName::NothingThere),
        TheTextOfAName::Theirs(why) => return Ok(AName::Theirs(why)),
        TheTextOfAName::Text(text) => text,
    };
    // What: the one `ExecStart=` value the file spells, or the reason its lines are not an earlier release's.
    // Why: a service with no command line starts nothing, so a file with none or with two is no service this tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = theOneSettingIn('ExecStart=', text)
    // ```
    let Some(written_command_line) = the_one_setting_in("ExecStart=", &text) else {
        return Ok(AName::Theirs(String::from(
            "it does not carry exactly one `ExecStart=` line",
        )));
    };
    // What: the folder a checkout's pair starts its pass in, which a machine-wide pair does not spell.
    // Why: the writer puts that line in one of the two shapes, so its absence is a value and not a missing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = theOneSettingIn('WorkingDirectory=', text)
    // ```
    let written_working_directory: Option<&str> = the_one_setting_in("WorkingDirectory=", &text);
    // What: whether the file's bytes are the text this build's writer makes of those two values.
    // Why: a line a person added, removed or changed makes the two differ, and that difference is the whole test of
    //  whose file this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (serviceUnitTextFromItsSettings(directory, command) !== text) return { kind: 'theirs', why: 'its lines are not the ones an earlier release wrote at that name' }
    // ```
    if service_unit_text_from_its_settings(written_working_directory, written_command_line) != text {
        return Ok(AName::Theirs(String::from(
            "its lines are not the ones an earlier release wrote at that name",
        )));
    }
    // What: this tool's own service unit, which records no store of its own.
    // Why: `None` is the sibling of the path unit's `Some(store)`: the command line names the store's pass and not the
    //  store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'ours' }
    // ```
    return Ok(AName::Ours(None));
}

/// What:
/// `fn what_an_earlier_release_wrote_at_the_enable_link(file: &Path) -> Result<AName, ToolchainError>` judges the name
/// `systemctl --user enable` links the earlier path unit under.
/// Why:
/// The one link this tool may remove is the one a manager made into the same folder's path unit,
/// and a link pointing anywhere else is a person's arrangement of their own files,
/// which stays where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAnEarlierReleaseWroteAtTheEnableLink(file: string): AName { if (lstatSync(file, { throwIfNoEntry: false })?.isSymbolicLink() !== true) return { kind: 'theirs', why: 'it is not the link `enable` makes, which is a symbolic link' }; const target = readlinkSync(file); const beside = join(dirname(file), '..', THE_EARLIER_PATH_UNIT_NAME); return target === beside || target === THE_EARLIER_PATH_UNIT_NAME || target === join(dirname(dirname(file)), THE_EARLIER_PATH_UNIT_NAME) ? { kind: 'ours' } : { kind: 'theirs', why: 'it points somewhere other than the earlier path unit in this folder' } }
/// ```
fn what_an_earlier_release_wrote_at_the_enable_link(
    file: &Path,
) -> Result<AName, ToolchainError> {
    // What: what stands at the link's name, without following it.
    // Why: a link is told apart from a file and a folder here, and only a link has a target to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = whatIsAt(file)
    // ```
    let Some(metadata) = what_is_at(file)? else {
        return Ok(AName::NothingThere);
    };
    // What: whether the entry is a symbolic link, which is the one shape a manager's link has.
    // Why: a folder or a plain file at that name is a person's, and so is a link this judgement never got to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isSymbolicLink()) return { kind: 'theirs', why: 'it is not the link `enable` makes, which is a symbolic link' }
    // ```
    if !metadata.file_type().is_symlink() {
        return Ok(AName::Theirs(String::from(
            "it is not the link `enable` makes, which is a symbolic link",
        )));
    }
    // What: the text the link holds, read without following it.
    // Why: where the link points is what tells a manager's link from a person's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = readlinkSync(file)
    // ```
    let target: PathBuf = match fs::read_link(file) {
        Ok(target) => target,
        Err(error) => {
            return Ok(AName::Theirs(format!(
                "its target could not be read: {error}"
            )));
        }
    };
    // What: the one target `enable` writes leaves the wants folder for the path unit beside it.
    // Why: a unit in the same folder is linked as `../<name>` and never as a path somewhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beside = join('..', THE_EARLIER_PATH_UNIT_NAME)
    // ```
    let beside_it: PathBuf = Path::new("..").join(THE_EARLIER_PATH_UNIT_NAME);
    // What: the two other spellings the same target may carry: the name alone and the path unit's whole path.
    // Why: `enable` writes the relative form, a person's shell may have written either, and both name the same file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byItsName = THE_EARLIER_PATH_UNIT_NAME; const byItsWholePath = join(dirname(dirname(file)), THE_EARLIER_PATH_UNIT_NAME)
    // ```
    let by_its_name: PathBuf = PathBuf::from(THE_EARLIER_PATH_UNIT_NAME);
    let by_its_whole_path: PathBuf = match file.parent().and_then(|wants| return wants.parent()) {
        Some(units) => units.join(THE_EARLIER_PATH_UNIT_NAME),
        None => return Ok(AName::Theirs(String::from("it stands in no folder"))),
    };
    if target == beside_it || target == by_its_name || target == by_its_whole_path {
        // What: this tool's own link, which records no store of its own.
        // Why: `None` is the path unit's `Some(store)`'s sibling, and the link names the unit rather than a store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'ours' }
        // ```
        return Ok(AName::Ours(None));
    }
    // What: a link that points somewhere else, which is a person's own.
    // Why: removing it would take away a name they chose to make, and the earlier path unit itself is judged apart
    //  from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'theirs', why: 'it points somewhere other than the earlier path unit in this folder' }
    // ```
    return Ok(AName::Theirs(String::from(
        "it points somewhere other than the earlier path unit in this folder",
    )));
}

/// What:
/// `fn the_text_of_a_file_this_tool_wrote(file: &Path) -> Result<TheTextOfAName, ToolchainError>` answers a name's text
/// when a plain file this tool could have written stands there.
/// Why:
/// Every judgement below needs the same three answers first,
/// and a link, a folder and a file whose bytes are not text are all somebody else's:
/// `fs::write` makes a plain file, so a link at one of these names was never that release's writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTextOfAFileThisToolWrote(file: string): { kind: 'nothing-there' } | { kind: 'theirs'; why: string } | { kind: 'text'; text: string }
/// ```
fn the_text_of_a_file_this_tool_wrote(
    file: &Path,
) -> Result<TheTextOfAName, ToolchainError> {
    // What: what stands at the name, without following a link there.
    // Why: the three shapes a name can hold are told apart before anything is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = whatIsAt(file)
    // ```
    let Some(metadata) = what_is_at(file)? else {
        return Ok(TheTextOfAName::NothingThere);
    };
    // What: whether a plain file stands there rather than a link or a folder.
    // Why: a link into a dotfiles folder is the state the second-pass read found reported as retired, and it is a
    //  person's arrangement rather than a file this tool wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile()) return { kind: 'theirs', why: 'it is a link or a folder rather than the file an earlier release wrote at that name' }
    // ```
    if !metadata.file_type().is_file() {
        return Ok(TheTextOfAName::Theirs(String::from(
            "it is a link or a folder rather than the file an earlier release wrote at that name",
        )));
    }
    // What: the file's bytes read as text, or the reason they are not text this tool writes.
    // Why: a unit file is text, so bytes that are not text are not a unit file this tool could have written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(file, 'utf8')
    // ```
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            return Ok(TheTextOfAName::Theirs(format!(
                "it could not be read as text: {error}"
            )));
        }
    };
    // What: the text, for the caller's comparison with this build's own writer.
    // Why: the judgement is that comparison, so nothing else is answered here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'text', text }
    // ```
    return Ok(TheTextOfAName::Text(text));
}

/// What:
/// What a name holds, as far as reading its text goes:
/// nothing,
/// somebody else's file with the reason it is theirs,
/// or the text of a plain file this tool could have written.
/// Why:
/// The three judgements below open with the same three answers,
/// so the walk to them stands once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheTextOfAName = { kind: 'nothing-there' } | { kind: 'theirs'; why: string } | { kind: 'text'; text: string }
/// ```
enum TheTextOfAName {
    /// Nothing stands at the name.
    NothingThere,
    /// Something that is not a file this tool wrote stands there, with the reason the report gives.
    Theirs(String),
    /// A plain file's text stands there, for the caller's comparison with this build's own writer.
    Text(String),
}

/// What:
/// `fn the_line_of_a_removal(removal: &TheRemoval, scope: &Scope) -> String` builds the one line an install prints for a
/// name it removed.
/// Why:
/// The line for the earlier path unit is the only place a person learns which store that unit watched and,
/// when that is not this install's own store,
/// the command that starts that store's pass again;
/// the other two names need no store, so their line ends where the pair's name does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfARemoval(removal: TheRemoval, scope: Scope): string
/// ```
fn the_line_of_a_removal(
    removal: &TheRemoval,
    scope: &Scope,
) -> String {
    // What: the sentence every removed name gets, naming the name and the pair it came from.
    // Why: a person reads which file of an earlier release this install retired.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = `toolchain service-install: removed ${removal.path}, left by an earlier release's pair, whose two names carried no store word`
    // ```
    let head: String = format!(
        "toolchain service-install: removed {}, left by an earlier release's pair, whose two names carried no \
         store word",
        shown_in_a_sentence(&removal.path)
    );
    // What: the store the retired path unit watched, when this removed name is that path unit.
    // Why: the enable link and the service record no store, so their line ends at the sentence above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = removal.watched; if (watched === undefined) return head
    // ```
    let Some(watched) = removal.watched.as_ref() else {
        return head;
    };
    if *watched == scope.toolchain_root {
        // What: this install's own store, which its own pair watches from now on.
        // Why: nothing is lost here, so the line says so rather than naming a command nobody has to run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${head}; that pair watched ${watched}, which this install's own pair watches from now on`
        // ```
        return format!(
            "{head}; that pair watched {}, which this install's own pair watches from now on",
            shown_in_a_sentence(watched)
        );
    }
    if *watched == scope.other_toolchain_root {
        // What: the command that starts the other store's pass again, spelled for that store's own scope.
        // Why: that store now has no unit at all, so until a person runs this its marker starts nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = scope.kind === 'repo' ? `mpm-shadow service-install -g` : `mpm-shadow service-install inside that checkout`
        // ```
        let command: String = match scope.kind {
            // What: a checkout's install retired a pair the machine-wide store watched.
            // Why: the machine-wide store's own install is the one that writes its pair, and it works from anywhere.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // theCommand('global', 'service-install', '')
            // ```
            ScopeKind::Repo => format!(
                "the machine-wide store, and nothing starts its pass again until a person runs `{}`",
                the_command(ScopeKind::Global, "service-install", "")
            ),
            // What: a machine-wide install retired a pair a checkout's store watched.
            // Why: a checkout's own install writes its pair, and it is run inside that checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // theCommand('repo', 'service-install', '') + ' inside that checkout'
            // ```
            ScopeKind::Global => format!(
                "a checkout's store, and nothing starts its pass again until a person runs `{}` inside that \
                 checkout",
                the_command(ScopeKind::Repo, "service-install", "")
            ),
        };
        return format!(
            "{head}; that pair watched {}, {command}",
            shown_in_a_sentence(watched)
        );
    }
    // What: a store that is neither of this account's two, which this run cannot name a command for.
    // Why: naming the wrong scope's command would send a person to a store that never held the pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${head}; that pair watched ${watched}, which is neither of this account's two stores`
    // ```
    return format!(
        "{head}; that pair watched {}, which is neither of this account's two stores",
        shown_in_a_sentence(watched)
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

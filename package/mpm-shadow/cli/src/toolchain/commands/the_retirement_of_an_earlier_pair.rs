//! What:
//! What a `service-install` run does with the three names an earlier release of this tool wrote for one store:
//! the enable link a manager made for its path unit,
//! the path unit,
//! and the one-shot service.
//! Why:
//! The pair an earlier release wrote carried no store word,
//! and this build writes one pair per store,
//! so an account that ran an earlier release holds both pairs until the earlier one goes.
//! Each name is judged before anything is removed and removed only when it holds exactly what that release wrote;
//! a file a person edited,
//! a link into their dotfiles folder and a folder standing at the name all stay where they are,
//! and the install's report names each one it left with the reason it stayed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-retirement-of-an-earlier-pair.ts
//! export function retireTheEarlierPair(unitDirectory: string): TheRetirement
//! export function theLinesOfARetirement(retirement: TheRetirement, scope: Scope): string[]
//! ```

/// Imports `fs` from `std`,
/// the file-system module whose call removes each name.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// the closed set of the system's own reasons a call failed,
/// beside the `std::io::Error` that carries one of them and the system's words.
use std::io::ErrorKind;
/// Imports the two path types:
/// `Path` is the borrowed shape every call here takes,
/// and `PathBuf` is the owned one a name is kept in.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`,
/// the failure this retirement refuses with.
use super::super::error::ToolchainError;
/// Imports the two stores a run can be in,
/// whose other value is the store an earlier pair may have watched instead.
use super::super::scope::{
    Scope,
    ScopeKind,
};
/// Imports the builder that spells a printed command with the scope of the run that prints it.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the two names an earlier release wrote,
/// which are the three paths this module judges.
use super::super::the_units_that_start_the_pass::{
    THE_EARLIER_PATH_UNIT_NAME,
    THE_EARLIER_SERVICE_UNIT_NAME,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The judgement of each name the earlier pair was written at,
/// which answers whether anything stands there,
/// whether it is this tool's own writing,
/// or who else's it is.
mod what_an_earlier_release_wrote_at_a_name;

/// Imports what this module uses from `self::what_an_earlier_release_wrote_at_a_name`:
/// the three judgements,
/// and the name a judgement answers with.
use self::what_an_earlier_release_wrote_at_a_name::{
    AName,
    what_an_earlier_release_wrote_at_the_enable_link,
    what_an_earlier_release_wrote_at_the_path_unit,
    what_an_earlier_release_wrote_at_the_service_unit,
};

/// What:
/// What the retirement of an earlier release's pair answers:
/// the names it removed,
/// the store the removed path unit watched,
/// and the names it left where they are.
/// Why:
/// The install prints one line per name either way,
/// and a person reading its output has to learn both what went and what stayed.
/// `Vec<PathBuf>` is an owning list of owned paths,
/// and its borrowed sibling `&[PathBuf]` would need a lifetime the caller does not have,
/// because these are built here and read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRetirement = { removed: string[]; watched: string | undefined; kept: [string, string][] }
/// ```
pub(super) struct TheRetirement {
    /// The names this install removed,
    /// in the order it removed them.
    removed: Vec<PathBuf>,
    /// The store the removed earlier path unit watched,
    /// which its `PathExists=` line spells.
    /// `None` is the sibling of `Some` here:
    /// the name may have been absent,
    /// and the link and the service record no store at all.
    watched: Option<PathBuf>,
    /// The names it left where they are,
    /// each beside the reason it stayed.
    kept: Vec<(PathBuf, String)>,
}

/// What:
/// `fn retire_the_earlier_pair(unit_directory: &Path) -> Result<TheRetirement, ToolchainError>` judges the three
/// names an earlier release of this tool wrote for one store,
/// removes the ones that hold exactly that release's own writing,
/// and answers what it removed and what it left where it was.
/// Why:
/// The owner's answer of 2026-12-07 gives each store a pair whose name carries its store,
/// so an account that ran an earlier release holds the earlier pair until it goes;
/// the retirement itself is this package's own design,
/// which that answer neither states nor forbids.
/// A name is judged by comparing its bytes with the text this build's own writer makes of the values the file itself
/// spells,
/// so a file a person edited is theirs and stays.
/// The three names go together or not at all,
/// because a path unit and its service are one unit.
/// The enable link is removed first when all three go,
/// so a manager that reloads between the removals finds no unit to enable rather than a link to a file that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireTheEarlierPair(unitDirectory: string): TheRetirement {
///   const judged = [theLink(file), thePathUnit(file), theService(file)]   // three AName values, nothing removed yet
///   const pairStays = judged[1].kind === 'somebody-elses' || judged[2].kind === 'somebody-elses'
///   // unlink each name that is 'ours', in the order link, path unit, service, only when the pair does not stay
/// }
/// ```
pub(super) fn retire_the_earlier_pair(
    unit_directory: &Path
) -> Result<TheRetirement, ToolchainError> {
    // What: the enable link a manager made for the earlier path unit,
    // and the two files of the earlier pair.
    // Why: `enable` links a unit into the wants folder of the target its `[Install]` section names,
    // and `WantedBy=default.target` is the one target either release's path unit names.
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
    // What: what stands at each of the three names,
    // judged before anything is removed.
    // Why: the link is judged against the path unit's own name and the pair is judged as one unit,
    // so all three answers have to be known before the first removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [link, pathUnit, service] = [theEnableLink(enabledLink), thePathUnit(earlierPathUnit), theService(earlierServiceUnit)]
    // ```
    let link_judged: AName = what_an_earlier_release_wrote_at_the_enable_link(&enabled_link)?;
    let path_unit_judged: AName = what_an_earlier_release_wrote_at_the_path_unit(&path_unit)?;
    let service_judged: AName = what_an_earlier_release_wrote_at_the_service_unit(&service_unit)?;
    // What: whether a file a person wrote at one of the two names keeps the whole pair where it is.
    // Why: the path unit and its service are one unit,
    // so a pair with one of the person's files in it keeps the other file and the link as well.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePairStays = pathUnit.kind === 'somebody-elses' || service.kind === 'somebody-elses'
    // ```
    let the_pair_stays: bool = matches!(&path_unit_judged, AName::SomebodyElses { .. })
        || matches!(&service_judged, AName::SomebodyElses { .. });
    // What: whether each of the three names holds exactly what this tool's writer makes of it.
    // Why: a name holding anything else is the reason the pair stays,
    // and these three tell which names to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [theLinkIsOurs, thePathUnitIsOurs, theServiceIsOurs] = [link, pathUnit, service].map((one) => one.kind === 'ours')
    // ```
    let the_link_is_ours: bool = matches!(&link_judged, AName::Ours { .. });
    let the_path_unit_is_ours: bool = matches!(&path_unit_judged, AName::Ours { .. });
    let the_service_is_ours: bool = matches!(&service_judged, AName::Ours { .. });
    // What: the store the earlier path unit watched,
    // when this tool's writer made that file.
    // Why: the install's line for that name says which store lost the pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = pathUnit.kind === 'ours' ? pathUnit.watched : undefined
    // ```
    let watched: Option<PathBuf> = match &path_unit_judged {
        AName::Ours {
            watched: store,
        } => store.clone(),
        _ => None,
    };
    // What: the names that stay,
    // each beside the reason the install's report gives.
    // Why: a person reads which of the three names this install left,
    // and why it left that one.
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
        // What: the reason this name gives,
        // when a person's file stands at it.
        // Why: that reason is the whole of what a person needs to know about the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judged.kind === 'somebody-elses') kept.push([file, judged.why])
        // ```
        if let AName::SomebodyElses {
            why,
        } = judged
        {
            kept.push((file.clone(), why.clone()));
        }
    }
    if the_pair_stays {
        // What: this tool's own files of the pair,
        // kept because the other file of it stayed.
        // Why: removing them would leave the person's file as half a unit,
        // which no manager can start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (thePathUnitIsOurs) kept.push([earlierPathUnit, 'the other file of its pair stayed'])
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
    // What: the names this call removes,
    // in the order it removes them.
    // Why: the enable link goes first,
    // so a manager that reloads after it finds no link to a file that is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toRemove: string[] = []
    // if (!thePairStays) { if (theLinkIsOurs) toRemove.push(enabledLink); if (thePathUnitIsOurs) toRemove.push(earlierPathUnit); if (theServiceIsOurs) toRemove.push(earlierServiceUnit) }
    // ```
    let mut to_remove: Vec<PathBuf> = Vec::new();
    if !the_pair_stays {
        if the_link_is_ours {
            to_remove.push(enabled_link);
        }
        if the_path_unit_is_ours {
            to_remove.push(path_unit.clone());
        }
        if the_service_is_ours {
            to_remove.push(service_unit);
        }
    }
    // What: the names this call removed,
    // in the order it removed them.
    // Why: the caller says one line about each,
    // and a removal it found nothing at is no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: string[] = []
    // ```
    let mut removed: Vec<PathBuf> = Vec::new();
    // What: which name of the three the earlier path unit is,
    // so the store's line is said about that one and no other.
    // Why: the two files are told apart by their names alone at this point,
    // and only the path unit's line carries a store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePathUnitName = THE_EARLIER_PATH_UNIT_NAME
    // ```
    let the_path_unit_name: &str = THE_EARLIER_PATH_UNIT_NAME;
    for file in to_remove {
        // What: `fs::remove_file(...)` asks the kernel to unlink the name and answers a `Result`.
        // Why: one call is the whole of the removal,
        // and its failure is the sentence below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = unlinkSync(file)
        // ```
        let outcome = fs::remove_file(&file);
        // What: what the removal answered,
        // read in three arms: it went,
        // it was not there,
        // or it could not go.
        // Why: an account that never ran an earlier release has nothing at these names,
        // which is no failure,
        // while a name that could not be removed leaves a pair beside the store's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.ok) removed.push(file)
        // else if (outcome.code === 'ENOENT') continue
        // else throw new Error(`cannot remove ${file}: ${outcome.message}`)
        // ```
        match outcome {
            // What: the name went,
            // so the caller says one line about it.
            // Why: a person reads which files of an earlier release this install retired.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'removed': removed.push(file)
            // ```
            Ok(()) => removed.push(file),
            // What: the name was not there,
            // which is the state of an account that ran no earlier release.
            // Why: nothing to remove is nothing to say,
            // and not a failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ENOENT': continue
            // ```
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            // What: the name is there and could not be removed,
            // so the whole install refuses and ends 1.
            // Why: a person learns which path stayed and the kernel's own words for it,
            // and the pair this install wrote stays for the store it named.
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
    // What: only the removed path unit names a store,
    // so a path unit that stayed leaves the answer without one.
    // Why: the report would otherwise name the store of a unit that still watches it,
    // which is the line of a retirement that did not happen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watchedThatWent = removed.some((one) => basename(one) === thePathUnitName) ? watched : undefined
    // ```
    let the_watched_store_that_went: Option<PathBuf> = if removed
        .iter()
        .any(|one| return one.file_name() == Some(the_path_unit_name.as_ref()))
    {
        watched
    } else {
        None
    };
    // What: the removals,
    // the store they took away,
    // and the names that stayed,
    // which is the install's report of the retirement.
    // Why: the caller prints one line per name rather than this function printing its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { removed, watched: watchedThatWent, kept }
    // ```
    return Ok(TheRetirement {
        removed,
        watched: the_watched_store_that_went,
        kept,
    });
}

/// What:
/// `fn the_lines_of_a_retirement(retirement: &TheRetirement, scope: &Scope) -> Vec<String>` builds the lines an install
/// prints about a retirement,
/// one per name it removed and one per name it left.
/// Why:
/// The line for the earlier path unit is the only place a person learns which store that unit watched and,
/// when that is not this install's own store,
/// the command that starts that store's pass again.
/// `Vec<String>` is an owning list of owned lines,
/// and its borrowed sibling `&[String]` would need a lifetime the caller does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesOfARetirement(retirement: TheRetirement, scope: Scope): string[]
/// ```
pub(super) fn the_lines_of_a_retirement(
    retirement: &TheRetirement,
    scope: &Scope,
) -> Vec<String> {
    // What: the lines this call has built so far.
    // Why: the removals come first and the names that stayed after them,
    // so a person reads what went before what stayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = []
    // ```
    let mut lines: Vec<String> = Vec::new();
    for path in &retirement.removed {
        // What: the store the retired pair watched,
        // when this removed name is the earlier path unit.
        // Why: the enable link and the service record no store,
        // so a line for either of them that named one would name a store twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const watched = basename(path) === THE_EARLIER_PATH_UNIT_NAME ? retirement.watched : undefined
        // ```
        let watched: Option<&PathBuf> = if path
            .file_name()
            .is_some_and(|name| return name == THE_EARLIER_PATH_UNIT_NAME)
        {
            retirement.watched.as_ref()
        } else {
            None
        };
        lines.push(the_line_of_a_removal(path, watched, scope));
    }
    for (file, why) in &retirement.kept {
        lines.push(format!(
            "toolchain service-install: left {} where it is, because {why}; nothing this tool did not write at that \
             name is removed",
            shown_in_a_sentence(file)
        ));
    }
    // What: the lines in the order the caller prints them.
    // Why: one line per name is the whole of this function's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines
    // ```
    return lines;
}

/// What:
/// `fn the_line_of_a_removal(path: &Path, watched: Option<&PathBuf>, scope: &Scope) -> String` builds the one line an
/// install prints for a name it removed.
/// Why:
/// The line for the earlier path unit is the only place a person learns which store that unit watched and,
/// when that is not this install's own store,
/// the command that starts that store's pass again;
/// the other two names need no store,
/// so their line ends where the pair's name does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfARemoval(path: string, watched: string | undefined, scope: Scope): string
/// ```
fn the_line_of_a_removal(
    path: &Path,
    watched: Option<&PathBuf>,
    scope: &Scope,
) -> String {
    // What: the sentence every removed name gets,
    // naming the name and the pair it came from.
    // Why: a person reads which file of an earlier release this install retired.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = `removed ${path}, left by an earlier release's pair, whose two names carried no store word`
    // ```
    let head: String = format!(
        "toolchain service-install: removed {}, left by an earlier release's pair, whose two names carried no \
         store word",
        shown_in_a_sentence(path)
    );
    // What: the store the retired path unit watched,
    // when this removed name is that path unit.
    // Why: the enable link and the service record no store,
    // so their line ends at the sentence above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (watched === undefined) return head
    // ```
    let Some(the_store) = watched else {
        return head;
    };
    // What: the line for a pair that watched this install's own store.
    // Why: nothing is lost there,
    // so the line says so rather than naming a command nobody has to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (watched === scope.toolchainRoot) return head + `; it watched ${watched}, which this install's own pair watches from now on`
    // ```
    if *the_store == scope.toolchain_root {
        return format!(
            "{head}; it watched {}, which this install's own pair watches from now on",
            shown_in_a_sentence(the_store)
        );
    }
    // What: the command that starts the other store's pass again,
    // spelled for that store's own scope.
    // Why: that store now has no unit at all,
    // so until a person runs this its marker starts nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = scope.kind === 'repo' ? 'the machine-wide store, and `mpm-shadow service-install -g`' : "a checkout's store, and `mpm-shadow service-install` inside that checkout"
    // ```
    if *the_store == scope.other_toolchain_root {
        let command: String = match scope.kind {
            // What: a checkout's install retired a pair the machine-wide store watched.
            // Why: the machine-wide store's own install writes its pair,
            // and it works from anywhere.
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
            // Why: a checkout's own install writes its pair,
            // and a person runs it inside that checkout.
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
            "{head}; it watched {}, {command}",
            shown_in_a_sentence(the_store)
        );
    }
    // What: a store that is neither of this account's two,
    // which this run cannot name a command for.
    // Why: naming the wrong scope's command would send a person to a store that never held the pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return head + `; it watched ${watched}, which is neither of this account's two stores`
    // ```
    return format!(
        "{head}; it watched {}, which is neither of this account's two stores",
        shown_in_a_sentence(the_store)
    );
}

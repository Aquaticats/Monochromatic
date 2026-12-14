//! What:
//! What a `setup` run does with the names two earlier releases of this program wrote for one store:
//! the enable link a manager made for a path unit,
//! the path unit,
//! and the one-shot service.
//! Why:
//! The first of those releases wrote one pair per account,
//! whose two names carried no store word,
//! and the second wrote one pair per store under the program's own earlier name `mpm-shadow`;
//! this build writes one pair per store under `chromapm`,
//! so an account that ran either earlier release holds pairs until those go.
//! Each name is judged before anything is removed and removed only when it holds exactly what that release wrote;
//! a file a person edited,
//! a link into their dotfiles folder,
//! a working program they put at the name and a folder standing there all stay where they are,
//! and the install's report names each one it left with the reason it stayed.
//! One scope's install retires the unsuffixed pair and its own store's suffixed pair,
//! and never the other store's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-retirement-of-an-earlier-pair.ts
//! export function retireTheEarlierPairs(unitDirectory: string, kind: ScopeKind): TheRetirement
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
/// Imports the two names of the pair that carried no store word,
/// and the two builders of this store's suffixed pair as that release named it.
use super::super::the_units_that_start_the_pass::{
    THE_EARLIER_PATH_UNIT_NAME,
    THE_EARLIER_SERVICE_UNIT_NAME,
    earlier_path_unit_name,
    earlier_service_unit_name,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The judgement of each name one pair an earlier release wrote stands at,
/// which answers whether anything stands there,
/// whether it is that release's own writing,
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
/// A pair of names an earlier release of this program wrote for one store,
/// together with whether that release appended the line a successful pass appends to the service of that pair.
/// Why:
/// Two generations of names stand on a person's disk at once,
/// and they differ in their names alone rather than in how a file is judged,
/// so one value carries each pair through the same walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APairAnEarlierReleaseWrote = { pathUnitName: string; serviceUnitName: string; aLineASuccessfulPassAppendsMayStand: boolean }
/// ```
struct APairAnEarlierReleaseWrote {
    /// The path unit's file name in that pair,
    /// which the enable link's own name and the report's lines are built from.
    path_unit_name: String,
    /// The one-shot service's file name in that pair,
    /// which no link and no report line names on its own.
    service_unit_name: String,
    /// Whether the service of that pair can carry the line a successful pass appends.
    /// The unsuffixed shape was written before that line existed and the suffixed one both with and without it.
    a_line_a_successful_pass_appends_may_stand: bool,
}

/// What:
/// One name this install removed,
/// beside the store the unit at that name watched when it was a path unit.
/// Why:
/// Only a path unit's own `PathExists=` line names a store,
/// so the report's line about a removal reads the store from the removal rather than from a name compared again.
/// `None` is the sibling of `Some(store)` here:
/// an enable link and a service name no store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ARemoval = { file: string; watched: string | undefined }
/// ```
struct ARemoval {
    /// The name this install removed.
    file: PathBuf,
    /// The store the removed path unit watched,
    /// which is read back out of that unit's own `PathExists=` line.
    watched: Option<PathBuf>,
}

/// What:
/// What the retirement of an earlier release's pairs answers:
/// the names it removed,
/// the names it left where they are,
/// and the path units whose enable links went with their files.
/// Why:
/// The install prints one line per name either way,
/// and a manager keeps a loaded path unit watching until the unit stops,
/// so the caller has to end the watch of every path unit whose enable link this install removed.
/// `Vec<ARemoval>` and `Vec<(PathBuf, String)>` are owning lists,
/// and their borrowed siblings would need a lifetime the caller does not have,
/// because these are built here and read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRetirement = { removed: ARemoval[]; kept: [string, string][]; watchesThatMayStillRun: string[] }
/// ```
pub(super) struct TheRetirement {
    /// The names this install removed,
    /// in the order it removed them.
    removed: Vec<ARemoval>,
    /// The names it left where they are,
    /// each beside the reason it stayed.
    kept: Vec<(PathBuf, String)>,
    /// The path units this install removed the enable link of,
    /// which are the watches a manager may still hold.
    watches_that_may_still_run: Vec<String>,
}

/// The methods of `TheRetirement`.
impl TheRetirement {
    /// What:
    /// `fn the_watches_that_may_still_run(&self) -> &[String]` answers the path units whose enable link this install
    /// removed.
    /// Why:
    /// The caller stops each of them once this store's own pair is enabled,
    /// and `&[String]` borrows a list it only reads;
    /// its owning sibling `Vec<String>` would copy names that are already here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theWatchesThatMayStillRun(): string[] { return this.watchesThatMayStillRun }
    /// ```
    pub(super) fn the_watches_that_may_still_run(&self) -> &[String] {
        return &self.watches_that_may_still_run;
    }
}

/// What:
/// `fn retire_the_earlier_pairs(unit_directory: &Path, kind: ScopeKind) -> Result<TheRetirement, ToolchainError>`
/// judges both pairs an earlier release of this program left in one unit folder,
/// removes the names that hold exactly that release's own writing,
/// and answers every removal and every name it left where it was.
/// Why:
/// The owner's answer of 2026-12-07 gives each store a pair whose name carries its store,
/// so an account that ran an earlier release holds that release's pairs until they go;
/// the retirement itself is this package's own design,
/// which that answer neither states nor forbids.
/// One scope's install writes one store's pair and retires the names that store used,
/// so both pairs are walked in one place and the caller prints one report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireTheEarlierPairs(unitDirectory: string, kind: ScopeKind): TheRetirement {
///   let all: TheRetirement = { removed: [], kept: [], watchesThatMayStillRun: [] }
///   for (const pair of thePairsAnEarlierReleaseWrote(kind)) { const one = retireOnePair(unitDirectory, pair); all = merge(all, one) }
///   return all
/// }
/// ```
pub(super) fn retire_the_earlier_pairs(
    unit_directory: &Path,
    kind: ScopeKind,
) -> Result<TheRetirement, ToolchainError> {
    // What: the answer this call has built so far, and one pair's answer as each pair is walked.
    // Why: one report is what the caller prints, and a removal that fails ends the whole walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let all: TheRetirement = { removed: [], kept: [], watchesThatMayStillRun: [] }
    // ```
    let mut all: TheRetirement = TheRetirement {
        removed: Vec::new(),
        kept: Vec::new(),
        watches_that_may_still_run: Vec::new(),
    };
    for pair in the_pairs_an_earlier_release_wrote(kind) {
        // What: `?` is the propagation operator:
        //  it hands the failure to this function's caller and carries on with the value when there is none.
        // Why: a removal that could not happen leaves a pair beside this store's own, and the install refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = retireOnePair(unitDirectory, pair)   // throws on a removal that failed
        // ```
        let one: TheRetirement = retire_one_pair(unit_directory, &pair)?;
        all.removed.extend(one.removed);
        all.kept.extend(one.kept);
        all.watches_that_may_still_run
            .extend(one.watches_that_may_still_run);
    }
    // What: both pairs' removals, left names and watches, as one answer.
    // Why: the caller prints one report and stops at most two watches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return all
    // ```
    return Ok(all);
}

/// What:
/// `fn the_pairs_an_earlier_release_wrote(kind: ScopeKind) -> [APairAnEarlierReleaseWrote; 2]` answers the two pairs
/// one scope's install judges:
/// the one whose names carried no store word,
/// and the one whose names carried this program's earlier name and this store's word.
/// Why:
/// The unsuffixed pair was one per account,
/// so it stands for whichever store wrote it last and both stores' installs retire it;
/// the store-suffixed pair belongs to one store,
/// so this scope's install retires its own and never the other store's,
/// which that store's own install writes.
/// The unsuffixed service was written before the line a successful pass appends existed,
/// and the store-suffixed one both with and without it,
/// so only the later pair can carry that line.
/// An array rather than a `Vec`,
/// because the count is two and the sibling `Vec<...>` would allocate for a list that never grows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePairsAnEarlierReleaseWrote = (kind: ScopeKind): APairAnEarlierReleaseWrote[] => [
///   { pathUnitName: THE_EARLIER_PATH_UNIT_NAME, serviceUnitName: THE_EARLIER_SERVICE_UNIT_NAME, aLineASuccessfulPassAppendsMayStand: false },
///   { pathUnitName: earlierPathUnitName(kind), serviceUnitName: earlierServiceUnitName(kind), aLineASuccessfulPassAppendsMayStand: true },
/// ]
/// ```
fn the_pairs_an_earlier_release_wrote(kind: ScopeKind) -> [APairAnEarlierReleaseWrote; 2] {
    // What: the two pairs, the one without a store word first.
    // Why: the older name is listed first, so the report reads in the order the releases came.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [the unsuffixed pair, this store's suffixed pair]
    // ```
    return [
        APairAnEarlierReleaseWrote {
            path_unit_name: String::from(THE_EARLIER_PATH_UNIT_NAME),
            service_unit_name: String::from(THE_EARLIER_SERVICE_UNIT_NAME),
            a_line_a_successful_pass_appends_may_stand: false,
        },
        APairAnEarlierReleaseWrote {
            path_unit_name: earlier_path_unit_name(kind),
            service_unit_name: earlier_service_unit_name(kind),
            a_line_a_successful_pass_appends_may_stand: true,
        },
    ];
}

/// What:
/// `fn retire_one_pair(unit_directory: &Path, pair: &APairAnEarlierReleaseWrote) -> Result<TheRetirement,
/// ToolchainError>` judges one pair's three names,
/// removes the ones that hold exactly that release's own writing,
/// and answers what it removed and what it left where it was.
/// Why:
/// A name is judged by comparing its bytes with the text that release's own writer made of the values the file itself
/// spells,
/// so a file a person edited is theirs and stays.
/// The three names go together or not at all,
/// because a path unit and its service are one unit.
/// The enable link is removed first when all three go,
/// so a manager that reloads between the removals finds no unit to enable rather than a link to a file that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireOnePair(unitDirectory: string, pair: APairAnEarlierReleaseWrote): TheRetirement {
///   const judged = [theLink(file), thePathUnit(file), theService(file)]   // three AName values, nothing removed yet
///   const pairStays = judged[1].kind === 'somebody-elses' || judged[2].kind === 'somebody-elses'
///   // unlink each name that is 'ours', in the order link, path unit, service, only when the pair does not stay
/// }
/// ```
fn retire_one_pair(
    unit_directory: &Path,
    pair: &APairAnEarlierReleaseWrote,
) -> Result<TheRetirement, ToolchainError> {
    // What: the enable link a manager made for that pair's path unit,
    // and the two files of the pair.
    // Why: `enable` links a unit into the wants folder of the target its `[Install]` section names,
    // and `WantedBy=default.target` is the one target either release's path unit names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [enabledLink, pathUnit, serviceUnit] = [join(unitDirectory, 'default.target.wants', pair.pathUnitName), join(unitDirectory, pair.pathUnitName), join(unitDirectory, pair.serviceUnitName)]
    // ```
    let enabled_link: PathBuf = unit_directory
        .join("default.target.wants")
        .join(&pair.path_unit_name);
    let path_unit: PathBuf = unit_directory.join(&pair.path_unit_name);
    let service_unit: PathBuf = unit_directory.join(&pair.service_unit_name);
    // What: what stands at each of the three names,
    // judged before anything is removed.
    // Why: the link is judged against the path unit's own name and the pair is judged as one unit,
    // so all three answers have to be known before the first removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [link, pathUnit, service] = [theEnableLink(enabledLink, pair.pathUnitName), thePathUnit(pathUnit), theService(serviceUnit, pair.aLineASuccessfulPassAppendsMayStand)]
    // ```
    let link_judged: AName =
        what_an_earlier_release_wrote_at_the_enable_link(&enabled_link, &pair.path_unit_name)?;
    let path_unit_judged: AName = what_an_earlier_release_wrote_at_the_path_unit(&path_unit)?;
    let service_judged: AName = what_an_earlier_release_wrote_at_the_service_unit(
        &service_unit,
        pair.a_line_a_successful_pass_appends_may_stand,
    )?;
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
    // What: whether each of the three names holds exactly what that release's own writer makes of it.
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
    // in the order it removes them,
    // each beside the store its unit watched.
    // Why: the enable link goes first,
    // so a manager that reloads after it finds no link to a file that is gone;
    // and only the path unit's own `PathExists=` line names a store, so only its removal carries one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toRemove: ARemoval[] = []
    // if (!thePairStays) {
    //   if (theLinkIsOurs) toRemove.push({ file: enabledLink, watched: undefined })
    //   if (thePathUnitIsOurs) toRemove.push({ file: pathUnit, watched })
    //   if (theServiceIsOurs) toRemove.push({ file: serviceUnit, watched: undefined })
    // }
    // ```
    let mut to_remove: Vec<ARemoval> = Vec::new();
    if !the_pair_stays {
        if the_link_is_ours {
            to_remove.push(ARemoval {
                file: enabled_link,
                watched: None,
            });
        }
        if the_path_unit_is_ours {
            to_remove.push(ARemoval {
                file: path_unit,
                watched: watched.clone(),
            });
        }
        if the_service_is_ours {
            to_remove.push(ARemoval {
                file: service_unit,
                watched: None,
            });
        }
    }
    // What: the names this call removed,
    // in the order it removed them.
    // Why: the caller says one line about each,
    // and a removal it found nothing at is no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed: ARemoval[] = []
    // ```
    let mut removed: Vec<ARemoval> = Vec::new();
    for removal in to_remove {
        // What: `fs::remove_file(...)` asks the kernel to unlink the name and answers a `Result`.
        // Why: one call is the whole of the removal,
        // and its failure is the sentence below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = unlinkSync(removal.file)
        // ```
        let outcome = fs::remove_file(&removal.file);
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
        // if (outcome.ok) removed.push(removal)
        // else if (outcome.code === 'ENOENT') continue
        // else throw new Error(`cannot remove ${removal.file}: ${outcome.message}`)
        // ```
        match outcome {
            // What: the name went,
            // so the caller says one line about it.
            // Why: a person reads which files of an earlier release this install retired.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'removed': removed.push(removal)
            // ```
            Ok(()) => removed.push(removal),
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
            // default: throw new Error(`cannot remove ${removal.file}, so this install leaves an earlier release's pair beside the store's own: ${error}`)
            // ```
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot remove {}, so this install leaves an earlier release's pair beside the store's own: \
                     {error}",
                    shown_in_a_sentence(&removal.file)
                )));
            }
        }
    }
    // What: the watch an earlier release started, when this pair's enable link went with its files.
    // Why: a manager keeps a loaded path unit watching until the unit stops,
    // so the caller has to end a watch whose link and files this install just removed;
    // a name whose link was not there was enabled by nobody and started nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watchesThatMayStillRun = theLinkIsOurs && !thePairStays ? [pair.pathUnitName] : []
    // ```
    let mut watches_that_may_still_run: Vec<String> = Vec::new();
    if the_link_is_ours && !the_pair_stays {
        watches_that_may_still_run.push(pair.path_unit_name.clone());
    }
    // What: the removals, the names that stayed, and the watch this pair's link pointed at,
    // which is this pair's answer.
    // Why: the caller prints one line per name and stops that watch once this store's own pair is enabled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { removed, kept, watchesThatMayStillRun }
    // ```
    return Ok(TheRetirement {
        removed,
        kept,
        watches_that_may_still_run,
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
    for removal in &retirement.removed {
        // What: the line for one removed name, beside the store its unit watched.
        // Why: only a removed path unit names a store,
        // and the line for either of the pair's other names would name one twice if it did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(theLineOfARemoval(removal.file, removal.watched, scope))
        // ```
        lines.push(the_line_of_a_removal(
            &removal.file,
            removal.watched.as_ref(),
            scope,
        ));
    }
    for (file, why) in &retirement.kept {
        lines.push(format!(
            "chromapm setup: left {} where it is, because {why}; nothing this tool did not write at that \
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
        "chromapm setup: removed {}, left by an earlier release of this program, whose names this build no \
         longer writes",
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
    // const command = scope.kind === 'repo' ? 'the machine-wide store, and `chromapm setup -g`' : "a checkout's store, and `chromapm setup` inside that checkout"
    // ```
    if *the_store == scope.other_toolchain_root {
        let command: String = match scope.kind {
            // What: a checkout's install retired a pair the machine-wide store watched.
            // Why: the machine-wide store's own install writes its pair,
            // and it works from anywhere.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // theCommand('global', 'setup', '')
            // ```
            ScopeKind::Repo => format!(
                "the machine-wide store, and nothing starts its pass again until a person runs `{}`",
                the_command(ScopeKind::Global, "setup", "")
            ),
            // What: a machine-wide install retired a pair a checkout's store watched.
            // Why: a checkout's own install writes its pair,
            // and a person runs it inside that checkout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // theCommand('repo', 'setup', '') + ' inside that checkout'
            // ```
            ScopeKind::Global => format!(
                "a checkout's store, and nothing starts its pass again until a person runs `{}` inside that \
                 checkout",
                the_command(ScopeKind::Repo, "setup", "")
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

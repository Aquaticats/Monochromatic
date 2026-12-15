//! What:
//!  The readiness directory and the results directory,
//!  against root ownership and the modes the design fixes.
//! Why:
//!  A waiting caller reads a readiness record and a receipt through these
//!  directories,
//!  so a folder this account cannot traverse silently starves every waiter,
//!  one another account can write lets that account answer for root,
//!  and a missing readiness folder sends a waiting caller nowhere.
//!  The results folder is the one the design's writer makes itself when a
//!  fresh boot has none,
//!  so its absence on a ready boot with no clone that may ask for a receipt is
//!  explained rather than faulted
//!  (`SPEC.md`,
//!  "The receipts"),
//!  while an absence beside a request that asks,
//!  or a path this account cannot read or that is not a folder,
//!  stays the finding or the unknown it was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkHandlerFolders(facts, readiness, requests); // pass | finding('owner'|'mode'|'folder') | unknown
//! ```

/// One check's answer,
/// and the three constructors every check builds it from.
use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
/// What one look at a path answered,
/// and the owner and modes the design fixes.
use super::handler_checks_paths_and_modes::{
    PathFacts,
    PathState,
    READINESS_DIRECTORY_MODE,
    RESULTS_DIRECTORY_MODE,
    ROOT_OWNER,
};
//region The root-owned folders

/// What:
///  The readiness directory and the results directory,
///  with the modes the design fixes.
/// Why:
///  The wrapper reads a readiness record and a receipt through these
///  directories,
///  so the directories must be traversable by the account and writable by
///  root alone,
///  and a missing one sends a waiting caller nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderFacts = { readiness: PathFacts; results: PathFacts };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderFacts {
    /// The directory one boot's readiness lives in.
    pub readiness: PathFacts,
    /// The directory the handler files receipts in.
    pub results: PathFacts,
}

/// One root-owned folder that must be traversable by the account.
fn folder_outcome(
    facts: &PathFacts,
    expected_mode: u32,
) -> Result<String, CheckOutcome> {
    let path: String = facts.path.display().to_string();
    return match &facts.state {
        PathState::Directory {
            owner,
            mode,
        } => {
            if *owner != ROOT_OWNER {
                return Err(finding(
                    "owner",
                    format!(
                        "{path} is owned by user {owner}, and only root writes the state a waiting caller reads"
                    ),
                ));
            }
            if *mode != expected_mode {
                return Err(finding(
                    "mode",
                    format!(
                        "{path} is mode {mode:04o}, and the design fixes {expected_mode:04o} so the account may traverse it and only root may write it"
                    ),
                ));
            }
            Ok(format!("{path} is root's, mode {mode:04o}"))
        }
        PathState::Absent => Err(finding(
            "folder",
            format!("{path} is not there, so no record or receipt can be read through it"),
        )),
        PathState::WrongKind {
            found,
        } => Err(finding(
            "folder",
            format!("{path} is not a directory ({found})"),
        )),
        PathState::File {
            ..
        } => Err(finding(
            "folder",
            format!("{path} is a file rather than a directory"),
        )),
        PathState::Unreadable {
            why,
        } => Err(unknown(format!(
            "{path} could not be looked at ({why}), so its ownership and mode are unproved"
        ))),
    };
}

/// What:
///  Whether a receipt may already be awaited on this boot,
///  so the results folder is one a waiting caller needs.
/// Why:
///  A route whose readiness check did not pass,
///  and a clone that may ask for work,
///  are the two states where the folder's absence leaves work unanswered,
///  and one readiness answer feeds both that check's line and this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const awaited = (readiness: CheckOutcome, aCloneAsksForWork: boolean): boolean => readiness.kind !== 'pass' || aCloneAsksForWork;
/// ```
fn a_receipt_may_be_awaited(
    readiness: &CheckOutcome,
    a_clone_may_ask: bool,
) -> bool {
    let route_is_ready: bool = matches!(readiness, CheckOutcome::Pass { .. });
    return !route_is_ready || a_clone_may_ask;
}

/// What:
///  Whether the results folder is there,
///  and whether an absent one is the state a fresh boot has.
/// Why:
///  The design's writer makes this root-owned folder itself when a fresh boot
///  has none,
///  so its absence on a ready boot no gathered request asks through has no
///  fault in it,
///  while its absence beside a clone that may ask,
///  a path of another kind and one this account cannot read stay as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = resultsFolderOutcome(facts, readiness, aCloneAsksForWork); // detail | finding('folder') | unknown
/// ```
fn results_folder_outcome(
    facts: &PathFacts,
    readiness: &CheckOutcome,
    a_clone_may_ask: bool,
) -> Result<String, CheckOutcome> {
    if !matches!(facts.state, PathState::Absent)
        || a_receipt_may_be_awaited(readiness, a_clone_may_ask)
    {
        return folder_outcome(facts, RESULTS_DIRECTORY_MODE);
    }
    let path: String = facts.path.display().to_string();
    return Ok(format!(
        "{path} is not there at this gather, so no receipt is readable through it: the design makes the writer create this root-owned folder of mode {RESULTS_DIRECTORY_MODE:04o} itself when a fresh boot has none"
    ));
}

/// What:
///  Whether both root-owned folders are there with the design's modes.
/// Why:
///  A folder this account cannot traverse silently starves every waiter,
///  and one another account can write lets that account answer for root,
///  while a results folder absent at this gather on a boot no clone may ask
///  through is the state the design's writer makes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = check_handler_folders(facts, readiness, aCloneAsksForWork); // pass | finding('owner'|'mode'|'folder') | unknown
/// ```
pub fn check_handler_folders(
    facts: &FolderFacts,
    readiness: &CheckOutcome,
    a_clone_may_ask: bool,
) -> CheckOutcome {
    let readiness_detail: String = match folder_outcome(&facts.readiness, READINESS_DIRECTORY_MODE)
    {
        Ok(detail) => detail,
        Err(outcome) => return outcome,
    };
    let results: String = match results_folder_outcome(&facts.results, readiness, a_clone_may_ask) {
        Ok(detail) => detail,
        Err(outcome) => return outcome,
    };
    return pass(format!("{readiness_detail}; {results}"));
}

//endregion

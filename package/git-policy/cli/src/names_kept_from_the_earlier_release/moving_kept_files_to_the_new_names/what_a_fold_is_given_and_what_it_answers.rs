//! What:
//!  What a fold is given and what it answers:
//!  the kinds of name it folds,
//!  the pair of spellings of each name,
//!  the process surroundings it reads,
//!  how the fold of one name ended,
//!  and what happened in one Git directory.
//! Why:
//!   Two files speak of these:
//!  the fold itself (`earlier_names_folded_into_current.rs`)
//!  and the lines it says (`what_a_fold_says_to_a_person.rs`),
//!  so they live here,
//!  in a file that reads only the names of `wrapper_names_old_and_new.rs`,
//!  which reads no other file of this folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type KeptKind = 'log' | 'folder';
//! type KeptName = { name: RenamedName; kind: KeptKind };
//! type FoldSurroundings = { earlierJournalsFolder?: string; procRoot: string };
//! type Outcome = 'nothing' | 'folded' | 'leftForALaterCommand' | 'busy' | { left: string[] } | { failed: string } | { stopped: string };
//! type FoldReport = { held?: Hold; outcomes: [RenamedName, Outcome][] };
//! ```

/// The folder below the state folder that the earlier release kept one journal per worktree in.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
/// The pair of spellings of one kept name:
/// the current one and the one an earlier release used.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::RenamedName;
/// The reason a look at an earlier program can hold a fold back,
/// which a report carries when it did.
use crate::names_kept_from_the_earlier_release::reading_one_process_command_line_to_find_the_earlier_service::earlier_service_process_look_answers::Hold;
/// The folder under a state folder that holds the service journals of every worktree.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::JOURNAL_FOLDER;
/// The OS string an environment variable holds.
use std::ffi::OsString;
/// The owned paths a fold reads:
/// the earlier journals folder and the process table.
use std::path::{
    Path,
    PathBuf,
};

/// What kind of thing a kept name is,
/// which decides how it folds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeptKind {
    /// A log of lines,
    /// which keeps numbered older copies beside the one under the current name.
    Log,
    /// A folder of saved copies,
    /// records or notices.
    Folder,
}

/// One kept name to fold.
#[derive(Clone, Copy, Debug)]
pub struct KeptName {
    /// The pair of spellings.
    pub name: RenamedName,
    /// How it folds.
    pub kind: KeptKind,
}

/// What the look at the earlier program needs from the process around it.
#[derive(Clone, Debug)]
pub struct FoldSurroundings {
    /// The folder an earlier release kept the commit service's journals in,
    /// one journal per worktree in the folder named below it by that worktree's instance,
    /// or nothing when the state folder that holds it is not known.
    pub earlier_journals_folder: Option<PathBuf>,
    /// The process table to look at.
    pub proc_root: PathBuf,
}

/// The path an environment variable holds,
/// or nothing when it is unset or empty.
fn non_empty_environment_path(name: &str) -> Option<PathBuf> {
    let value: OsString = std::env::var_os(name)?;
    if value.is_empty() {
        return None;
    }
    return Some(PathBuf::from(value));
}

/// What:
///  The state folder under the home folder,
///  or nothing when no home is set.
fn home_state_dir() -> Option<PathBuf> {
    let home: PathBuf = non_empty_environment_path("HOME")?;
    return Some(home.join(".local").join("state"));
}

/// What:
///  The folder an earlier release kept the commit service's journals in,
///  below the state folder that holds every folder this program writes.
/// Why:
///   The look at an earlier program recognises a helper by the journal it was started for,
/// so the fold must name the folder that helper wrote in,
/// and one function states the shape so a control can hold it to the landing file's own derivation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function earlierJournalsFolder(stateDir: string): string // `${stateDir}/cli-git/service`
/// ```
pub(crate) fn earlier_journals_folder(state_dir: &Path) -> PathBuf {
    return state_dir.join(DATA_FOLDER.earlier).join(JOURNAL_FOLDER);
}

impl FoldSurroundings {
    /// The surroundings of this process:
    /// its environment and the live process table.
    pub fn of_this_process() -> Self {
        let named: Option<PathBuf> = non_empty_environment_path("XDG_STATE_HOME");
        let state_dir: Option<PathBuf> = named.or_else(home_state_dir);
        // The folder an earlier release kept one journal per worktree in, under that state folder, or nothing.
        let mut earlier_journals: Option<PathBuf> = None;
        if let Some(state) = state_dir {
            earlier_journals = Some(earlier_journals_folder(state.as_path()));
        }
        return FoldSurroundings {
            earlier_journals_folder: earlier_journals,
            proc_root: PathBuf::from("/proc"),
        };
    }
}

/// How the fold of one kept name ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Nothing existed twice.
    Nothing,
    /// The earlier name is gone and its content is under the current name.
    Folded,
    /// A program still has the moved log open for writing:
    /// every byte it held so far is in the current log,
    /// nothing is said,
    ///  and a later command adds what the program writes next and removes the moved log once the program has closed it.
    LeftForALaterCommand,
    /// Another process is folding it.
    Busy,
    /// Entries of the earlier folder stayed where they were;
    /// each is listed.
    Left(Vec<PathBuf>),
    /// The file system refused;
    /// the message names the cause.
    /// Everything is still in place.
    Failed(String),
    /// A control stopped the fold.
    Stopped(&'static str),
}

/// What happened in one Git directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FoldReport {
    /// Why nothing was folded,
    /// when an earlier program may be writing.
    pub held: Option<Hold>,
    /// The outcome of each name that existed twice.
    pub outcomes: Vec<(RenamedName, Outcome)>,
}

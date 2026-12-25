//! What:
//! One look at the computer:
//! the table read,
//! every `pause.pid` read after it,
//! and the groups judged from the two.
//! Why:
//! The pass looks once,
//! and looks again in the same way just before it signals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function look(env: PauseEnvironment, scope: Scope, deadline: Deadline): Look // throws the reason
//! ```

/// The judgement.
use super::judgement::{
    Group,
    judge,
};
/// The reading of the names.
use super::runtime_folders::named_by_a_pause_file;
/// The reading of the table.
use super::table::read_table;
/// The environment,
/// the scope and the path of a folder's pause file.
use super::{
    PauseEnvironment,
    Scope,
    runtime_folder_pause_file,
};
/// The run's deadline.
use monochromatic_old_leftover_removal::deadline::Deadline;
/// The owned path of the file that does not count.
use std::path::PathBuf;

/// What one look found.
pub(super) struct Look {
    /// The groups of the scope.
    pub(super) groups: Vec<Group>,
}

/// What:
///     `impl Look` gives the type its method.
/// Why:
///     The second look is compared with a group of the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Look { stillDead(group: Group): boolean }
/// ```
impl Look {
    /// Whether this look holds a dead group of exactly the same processes,
    /// each with the same start time.
    pub(super) fn still_dead(
        &self,
        group: &Group,
    ) -> bool {
        // What: the loop answers true at the first dead group with the same members.
        // Why: a group that gained,
        // lost or replaced a member is a different one.
        for other in &self.groups {
            if other.kept.is_none() && other.identities() == group.identities() {
                return true;
            }
        }
        return false;
    }
}

/// What:
///     `fn look(..) -> Result<Look, String>` reads and judges.
/// Why:
///     The names are read after the table,
///     so a `pause.pid` written while the table was read is still seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function look(env, scope, deadline): Look
/// ```
pub(super) fn look(
    environment: &PauseEnvironment<'_>,
    scope: &Scope,
    deadline: &Deadline,
) -> Result<Look, String> {
    let table = read_table(environment, deadline)?;
    // What: `match` over the two shapes of `Scope`; `Some(..)` is "this file".
    // Why: the folder being deleted does not count as naming its own pause process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ignored = scope === 'every' ? undefined : pauseFile(scope.folder)
    // ```
    let ignored: Option<PathBuf> = match scope {
        Scope::Every => None,
        Scope::OfARuntimeFolderBeingDeleted(folder) => Some(runtime_folder_pause_file(folder)),
    };
    let named = named_by_a_pause_file(
        environment,
        &table.referred_to,
        ignored.as_deref(),
        deadline,
    )?;
    // What: `if let` reads the file only when there is one to read; `ok()` turns a failure into "nothing".
    // Why: a folder without a readable number has no pause process of its own to end.
    let mut target: Option<i32> = None;
    if let Some(file) = ignored
        && let Ok(text) = std::fs::read_to_string(file)
    {
        target = text.trim().parse::<i32>().ok();
    }
    return Ok(Look {
        groups: judge(environment, &table, &named, scope, target),
    });
}

//! What:
//!  The commands a repair prints for a person to run by hand,
//!  in the order the repair's own words name them,
//!  each in the task namespace the worktree's own layout holds.
//! Why:
//!  A repair that cannot finish says what the person runs to finish it,
//!  and the words that say so are printed by more than one file:
//!  the toolchain repair and its install report the command in their findings,
//!  and the relink notice prints the same command for a relink given up on.
//!  The command therefore lives in a file of its own that both name,
//!  rather than in either one,
//!  so neither file uses the other to say one word.
//!  A checkout made before the rename of `mpm-shadow` to `chromapm`
//!  keeps the `toolchain:*` tasks and one made after it keeps the `chromapm:*` tasks,
//!  so a command naming the other namespace names a task the worktree it is printed in does not have.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const manualCommand = (worktree: string) => 'mise run chromapm:install';
//! ```

/// What:
///  Which of the two toolchain layouts `worktree` holds,
///  which is what decides the task namespace its tasks have.
/// Why:
///  The layout is read from the worktree's own lock file,
///  so the command and the program the repair would start are decided by the same fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsTheNewestLock } from './package_repair_toolchain/layout';
/// ```
use crate::repairing_installed_packages::package_repair_toolchain::layout::holds_the_newest_lock;
/// What:
///  `Path` is a borrowed filesystem path,
///  whose owned sibling is `PathBuf`.
/// Why:
///  The worktree whose command these words name is borrowed for the length of one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from './paths';
/// ```
use std::path::Path;

/// What:
///  `CHROMAPM_INSTALL` is a name bound to a borrowed string literal:
///  `&str` is a read-only view of UTF-8 bytes baked into the binary,
///  and its sibling `String` would be an owned buffer on the heap.
/// Why:
///  The command is a fixed word this release prints,
///  so nothing here needs to grow or be freed.
/// Gotcha:
///  `&str` is not a character list:
///  it is a byte view that must be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHROMAPM_INSTALL = "mise run chromapm:install";
/// ```
const CHROMAPM_INSTALL: &str = "mise run chromapm:install";

/// What:
///  The same command in the task namespace a checkout older than the rename has.
/// Why:
///  A worktree that keeps `toolchain.lock.json` has the `toolchain:*` tasks and no `chromapm:*` one,
///  so the command printed there must be this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EARLIER_INSTALL = "mise run toolchain:install";
/// ```
const EARLIER_INSTALL: &str = "mise run toolchain:install";

/// What:
///  The command that rebuilds `worktree`'s toolchain links,
///  as the worktree's own layout spells it.
/// Why:
///  A person told to run a task their checkout does not have is handed no remedy,
///  and this is the one word the repair and the relink notice both print.
///  The absent `;` makes each branch's value the function's return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manualCommand(worktree: string): string {
///   return holdsTheNewestLock(worktree) ? CHROMAPM_INSTALL : EARLIER_INSTALL;
/// }
/// ```
pub fn manual_command(worktree: &Path) -> &'static str {
    if holds_the_newest_lock(worktree) {
        // What: `return` hands this borrowed literal back as the function's answer.
        // Why:  this worktree's tasks live under `chromapm:`.
        // In TS: `return CHROMAPM_INSTALL`
        return CHROMAPM_INSTALL;
    }
    // What: the tail expression answers the older namespace's command.
    // Why:  this worktree predates the rename, so `mise run toolchain:install` is the task it has.
    // In TS: `return EARLIER_INSTALL;`
    return EARLIER_INSTALL;
}

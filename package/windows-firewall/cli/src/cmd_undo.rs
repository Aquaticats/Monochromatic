//! What:
//!     `wfwc undo` lists recorded firewall changes or reverses the newest one.
//! Why:
//!     Every change wfwc records can be taken back without editing entries by hand,
//!     because the journal stores both the rules removed and the rules added.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // command handler: list journal entries or pop the last entry and restore its state.
//! ```

/// What:
///     imports `Result`,
///     the crate's success-or-error return type;
///     its sibling `Option<T>` carries a missing value with no error explanation.
/// Why:
///     `undo` returns `Result` so a failed journal read or firewall write reaches `main`,
///     and `main` prints the error and sets the exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import: TS reports failure by throwing an Error up to main.
/// ```
use wfwc_core::Result;

/// What:
///     imports `FirewallBackend`,
///     the trait that both the real COM firewall
///     and the in-memory test double implement.
/// Why:
///     `undo` only calls trait methods,
///     so the same code works against Windows
///     and against a fake backend without changing any line here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;

/// What:
///     imports the `journal` module,
///     which reads and writes the file of past changes.
/// Why:
///     `undo` needs the last recorded change and the file path it lives at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readJournal, undoLast } from './journal';
/// ```
use wfwc_core::journal;

/// What:
///     imports `UndoArgs`,
///     the parsed options for the `undo` command.
/// Why:
///     The handler reads `args.list` to choose between showing the list and undoing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UndoArgs } from './args';
/// ```
use crate::args::UndoArgs;

/// What:
///     imports the following names from the crate's output helpers:
///     `self`,
///     the output module itself;
///     `GOOD`,
///     the green success style;
///     `local_time`,
///     which formats a stored timestamp for display;
///     `paint`,
///     which wraps text in an ANSI style.
/// Why:
///     `undo` prints timestamps and styled success text through these helpers,
///     so every command keeps the same colours and time format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, GOOD } from './output';
/// import { localTime, paint } from './output';
/// ```
use crate::output::{
    self,
    GOOD,
    local_time,
    paint,
};

/// What:
///     `fn undo` lists the recorded rule changes,
///     or reverses the newest change,
///     restoring folder rules and the rules that change added or removed.
/// Why:
///     A destructive firewall edit should be reversible from the same command line,
///     so a mistake does not send the person back to Windows' firewall window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function undo(firewall: FirewallBackend, args: UndoArgs, json: boolean): void;
/// ```
pub fn undo(
    firewall: &dyn FirewallBackend,
    args: &UndoArgs,
    json: bool,
) -> Result<()> {
    if args.list {
        // What:
        //     `journal::read(&journal::path())?` reads the journal file;
        //     `&journal::path()` borrows the path as a read-only reference,
        //     and `?` returns the error immediately when reading fails.
        // Why:
        //     Listing only needs the stored changes, so it never opens the firewall.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changes = readJournal(journalPath()); // throws on failure
        // ```
        let changes = journal::read(&journal::path())?;
        if json {
            // The `&changes` borrow lets the JSON writer read the vector without taking ownership.
            return output::json(&changes);
        }
        if changes.is_empty() {
            outln!("no changes are recorded");
        }
        // `rev` walks backward so the newest change prints first.
        for change in changes.iter().rev() {
            outln!("{}  {}", local_time(&change.at), change.what);
        }
        return Ok(());
    }
    // What:
    //     `journal::undo_last(firewall, &journal::path())?` asks the journal to reverse
    //     the newest recorded change; the path is borrowed read-only and `?` propagates failure.
    // Why:
    //     This is the one place that actually touches the firewall for an undo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const change = undoLast(firewall, journalPath()); // throws on failure
    // ```
    // Say what is about to be reversed: the newest change may be older than the person expects.
    if !args.yes {
        let changes = journal::read(&journal::path())?;
        if let Some(newest) = changes.last()
            && !crate::confirm::ask(&format!(
                "Undo \"{}\" from {}?",
                newest.what,
                local_time(&newest.at)
            ))?
        {
            outln!("nothing was changed");
            return Ok(());
        }
    }
    let change = journal::undo_last(firewall, &journal::path())?;
    // `if let Some(watches) = &change.folders` extracts the optional folder snapshot,
    // borrowing it in place; the absent case does nothing because no folder list was recorded.
    if let Some(watches) = &change.folders {
        // The `?` on this config load returns early if the config file cannot be read.
        let mut config = wfwc_core::config_store::load()?;
        // What:
        //     `watches.clone()` makes an owned deep copy of the recorded folder list,
        //     so the shared journal entry keeps its own list after this assignment.
        // Why:
        //     the config struct owns its fields, so it cannot borrow from the journal entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // config.watches = structuredClone(watches);
        // ```
        config.watches = watches.clone();
        // The trailing `?` returns early if saving the restored config fails.
        wfwc_core::config_store::save(&config)?;
        // `sweep` computes the rules the restored folder list needs, using borrowed inputs.
        let report = wfwc_core::sweep::sweep(firewall, &config)?;
        wfwc_core::plan::apply(firewall, &report.plan)?;
    }
    if json {
        // `&change` lends the recorded change to the serializer until the response is written.
        return output::json(&change);
    }
    outln!(
        "{} undid \"{}\" from {}",
        paint(GOOD, "done:"),
        change.what,
        local_time(&change.at)
    );
    return Ok(());
}

//! Writing one own file:
//! the note before and after,
//! append,
//! rewrite,
//! and failures.

/// Import the count of bytes one write adds.
use super::bytes_of_a_write::planned_bytes;
/// Import the slot of one own numbered file.
use super::opening::OwnFileSlot;
/// Import the note key of the pending write.
use super::state::pending_note_key;
/// Import the two folder traits and the failure shape.
use super::traits::{
    AppFolder,
    CacheFolder,
};
/// What:
/// imports `super::types::WriteFailure` so this file can reach the shared types and helpers it names.
use super::types::WriteFailure;
/// Import the I/O result type and error kind.
use std::io;

/// What:
///     `#[path = "write_plan.rs"] mod write_plan;`
///     declares the sibling module that holds the write plan and outcome shapes.
/// Why:
///     The shapes live there so this file keeps the writing steps and stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as writePlan from "./write_plan";
/// ```
#[path = "write_plan.rs"]
mod write_plan;
/// What:
///     `pub(crate) use self::write_plan::{WriteOutcome, WritePlan};` brings the two shapes back into this module.
/// Why:
///     The library and other modules still name them through `writing`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WriteOutcome, WritePlan } from "./write_plan";
/// ```
pub(crate) use self::write_plan::{
    WriteOutcome,
    WritePlan,
};
/// What:
///     `#[path = "writing_one_file.rs"] mod writing_one_file;`
///     declares the sibling module that performs one own-file write.
/// Why:
///     The single-file write steps live there so this file keeps the rewrite fallback and stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as writingOneFile from "./writing_one_file";
/// ```
#[path = "writing_one_file.rs"]
mod writing_one_file;
/// What:
///     `use self::writing_one_file::write_one_file;` brings the single-file write step into scope.
/// Why:
///     The write performer calls it for its first try and the whole-file retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeOneFile } from "./writing_one_file";
/// ```
use self::writing_one_file::write_one_file;

/// What:
/// `pub(crate) fn perform_write(...) -> Result<WriteOutcome, WriteFailure>` runs one planned facts or listening write.
/// Why:
/// both files share verification,
/// the pending note before the write,
/// the forced sync,
/// the read-back of a new file,
/// and the older-file deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performWrite(folder, app, slot, plan, earlier): WriteOutcome { ... }
/// ```
pub(crate) fn perform_write(
    folder: &dyn CacheFolder,
    app: &mut dyn AppFolder,
    slot: &mut OwnFileSlot,
    plan: &WritePlan<'_>,
    earlier_write_worked: bool,
) -> Result<WriteOutcome, WriteFailure> {
    // What:     A folder known to take no additions gets the whole file at once.
    //           `mut` lets the call below set the flag.
    // Why:      Adding is not tried again at each write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeFile = slot.takesNoAdditions; const refused = { byFolder: false };
    // ```
    let checked_after_closing: bool = slot.takes_no_additions;
    let mut folder_refused: bool = false;
    let first = write_one_file(
        folder,
        app,
        slot,
        plan,
        earlier_write_worked,
        checked_after_closing,
        &mut folder_refused,
    );
    // What:     `let Err(..) = first else` keeps going only when the write failed.
    // Why:      A success is the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first.ok) return first;
    // ```
    let Err(mut failed) = first else {
        return first;
    };
    if folder_refused && !checked_after_closing && says_the_operation_is_not_possible(&failed.error)
    {
        // What:     Read the note of the intended position before the second try replaces it.
        //           `.ok().flatten()` turns "could not read" into "there is none".
        // Why:      Where the second try fails too, only this note says what a half-added file may hold,
        //           and without it the next write would take the own file for another device's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const intended = tryOrUndefined(() => app.readNote(pendingKey));
        // ```
        let pending_key: String = pending_note_key(slot.kind);
        let intended: Option<Vec<u8>> = app.read_note(&pending_key).ok().flatten();
        match write_one_file(
            folder,
            app,
            slot,
            plan,
            earlier_write_worked,
            true,
            &mut folder_refused,
        ) {
            Ok(outcome) => {
                tracing::info!(error = ?failed.error, "the folder takes no additions; the file is written anew from now on");
                slot.takes_no_additions = true;
                return Ok(outcome);
            }
            Err(second) => {
                tracing::debug!(error = ?second.error, "writing the whole file failed too");
                if let Some(bytes) = intended
                    && let Err(error) = app.write_note(&pending_key, &bytes)
                {
                    tracing::warn!(?error, "could not put the pending write note back");
                }
            }
        }
    }
    // The first failure is the one told: it is the folder's answer to the ordinary write.
    failed.bytes_needed = planned_bytes(plan, slot);
    return Err(failed);
}

/// What:
///     `fn says_the_operation_is_not_possible(error: &io::Error) -> bool`.
///     `&io::Error` lends the error;
///     `raw_os_error` is the number the system answered with,
///     when there is one.
///     On Linux 1 is "operation not permitted",
///     5 "input/output error" and 29 "illegal seek".
/// Why:
///     A mount that takes only whole files answers an addition with one of these.
///     A full drive,
///     a drive that left or one that does not answer does not,
///     and writing the whole file there would cost more and help nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saysNotPossible = (error) => ["EPERM", "EACCES", "ENOSYS", "EOPNOTSUPP", "EIO", "ESPIPE"].includes(error.code);
/// ```
fn says_the_operation_is_not_possible(error: &io::Error) -> bool {
    // What:     `matches!` is true when the value has one of the listed shapes; `|` reads "or".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ["PermissionDenied", "Unsupported"].includes(error.kind) || [1, 5, 29].includes(error.errno);
    // ```
    return matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
    ) || matches!(error.raw_os_error(), Some(1 | 5 | 29));
}

//! What:
//!  One plan file's bytes,
//!  read from the open file whose kind,
//!  owner and size were checked,
//!  and the control's step in the instant before its bytes are read.
//! Why:
//!  A folder another account may write can swap the name after any check made by path,
//!  so the kind,
//!  the owner and the size come from the open file,
//!  and the bounded read takes the bytes of that same open file.
//!  The test-only step stays beside this read because it holds the instant between the size check and the read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const file = openPlainFileAt(folder, name); const metadata = await file.stat(); checkRecordStanding(metadata, folderOwner); return readBounded(file, LIMIT);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::folder_and_record_ownership::{
    RecordStanding,
    record_standing,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file_at,
    read_bounded,
};
use std::path::Path;

/// The largest one plan file this reader reads.
/// A plan records names and identities rather than history,
/// so this bound is the read's own runaway guard and not a grammar's limit.
pub(crate) const PLAN_READ_MAXIMUM_BYTES: u64 = 262_144;

/// What:
///  One plan's bytes,
///  read from the open file whose kind,
///  size and owner were checked.
/// Why:
///  A folder another account may write can swap the name after any check made by path,
///  so the kind,
///  the owner and the size come from the open handle,
///  and the bounded read takes the bytes of that same open file.
///
/// # Errors
/// The sentence that says why the plan was not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readAPlanFile(folder, name, path, folderOwner);
/// ```
pub(crate) fn read_a_plan_file(
    folder: &std::fs::File,
    name: &str,
    path: &Path,
    folder_owner: u32,
) -> Result<Vec<u8>, String> {
    let file: std::fs::File = match open_plain_file_at(folder, Path::new(name)) {
        Ok(opened) => opened,
        Err(error)
            if error.raw_os_error() == Some(libc::ELOOP)
                || error.kind() == std::io::ErrorKind::InvalidInput =>
        {
            return Err(String::from("it is not a regular file"));
        }
        Err(error) => {
            return Err(format!("it could not be read ({error})"));
        }
    };
    let metadata: std::fs::Metadata = match file.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!("it could not be examined ({error})"));
        }
    };
    if let RecordStanding::OwnedBy(actual) = record_standing(&metadata, folder_owner) {
        return Err(format!(
            "it is not owned by the account that owns the plan folder (it belongs to account {actual})"
        ));
    }
    if metadata.len() > PLAN_READ_MAXIMUM_BYTES {
        return Err(format!(
            "it holds more bytes ({}) than this reader reads ({PLAN_READ_MAXIMUM_BYTES})",
            metadata.len()
        ));
    }
    // What: a control may grow the plan file on this thread after its size was checked and before its bytes are read.
    // Why: the reader's size bound must refuse a file that grows after the look, not only one already past it.
    #[cfg(test)]
    play_before_the_plans_bytes_are_read(path);
    #[cfg(not(test))]
    let _ = path;
    let bytes: Vec<u8> = match read_bounded(file, PLAN_READ_MAXIMUM_BYTES) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
            return Err(format!(
                "it holds more bytes than this reader reads ({PLAN_READ_MAXIMUM_BYTES})"
            ));
        }
        Err(error) => {
            return Err(format!("it could not be read ({error})"));
        }
    };
    return Ok(bytes);
}

// What: a control may run one step on its own thread in the instant after a plan file's size was checked and before
//       its bytes are read.
// Why: a file that grows past the limit between the size check and the read must be refused by the read alone, which
//      no fixture can guarantee without holding that instant.
//
// In TS you'd write (pseudocode):
// ```ts
// let BEFORE_THE_PLANS_BYTES_ARE_READ: ((path: string) => void) | undefined;
// ```
#[cfg(test)]
thread_local! {
    /// The step the control on this thread runs in that instant.
    static BEFORE_THE_PLANS_BYTES_ARE_READ: std::cell::RefCell<Option<Box<dyn FnOnce(&Path)>>> = const { std::cell::RefCell::new(None) };
}

/// What:
///  The guard that ends a control's step when it drops.
/// Why:
///  A step that stayed set after its test would grow the plan file of the next test on the same thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BeforeThePlansBytesAreReadGuard { /* restores the hook on dispose */ }
/// ```
#[cfg(test)]
pub(crate) struct BeforeThePlansBytesAreReadGuard;

#[cfg(test)]
impl Drop for BeforeThePlansBytesAreReadGuard {
    fn drop(&mut self) {
        BEFORE_THE_PLANS_BYTES_ARE_READ.with(|slot| {
            *slot.borrow_mut() = None;
        });
    }
}

/// What:
///  Set `step` to run on this thread before a plan file's bytes are read.
/// Why:
///  A control's subject is what the bounded read answers when the file grows after the size was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guard = inAControlBeforeThePlansBytesAreRead((path) => append(path));
/// ```
#[cfg(test)]
pub(crate) fn in_a_control_before_the_plans_bytes_are_read(
    step: impl FnOnce(&Path) + 'static
) -> BeforeThePlansBytesAreReadGuard {
    BEFORE_THE_PLANS_BYTES_ARE_READ.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(step));
    });
    return BeforeThePlansBytesAreReadGuard;
}

/// What:
///  Run the step a control set for this thread,
///  if any.
/// Why:
///  Every read of a plan calls it so the control's growth lands in the instant it means to test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playBeforeThePlansBytesAreRead(path: string) { const step = BEFORE_THE_PLANS_BYTES_ARE_READ; BEFORE_THE_PLANS_BYTES_ARE_READ = undefined; step?.(path); }
/// ```
#[cfg(test)]
fn play_before_the_plans_bytes_are_read(path: &Path) {
    let step: Option<Box<dyn FnOnce(&Path)>> =
        BEFORE_THE_PLANS_BYTES_ARE_READ.with(|slot| return slot.borrow_mut().take());
    if let Some(run) = step {
        run(path);
    }
}

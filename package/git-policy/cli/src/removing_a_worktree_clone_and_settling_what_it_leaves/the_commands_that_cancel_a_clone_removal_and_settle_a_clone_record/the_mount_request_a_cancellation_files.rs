//! What:
//!  The reversing request the cancellation files,
//!  opened from the slot's own record when the command first asks for one.
//! Why:
//!  The release answer needs the clone's dataset and its recorded GUID
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request`),
//!  and the command learns them from the record it proves,
//!  which is a read the grammar cannot make before the command runs.
//!  Reading the record here is sound because the command holds the slot's claim from before the act to after it,
//!  and the add takes the same claim
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_removal_claim`),
//!  so no add or removal of that slot can rewrite the record in between.
//!  A read that refused or a clone the record does not name is the command's own
//!  refusal for a request it could not write,
//!  and it is taken before the property is written,
//!  so a refusal leaves the clone as it stood.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const writer = new TheMountRequestFiledWhenAsked(commonDir, 'one');
//! writer.requestTheMount(intent); // reads `one.binding`, then LiveTheMountRequest.open(...)
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    LiveTheMountRequest,
    MountAnswer,
    TheMountRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    read_the_recorded_binding,
};
use std::cell::OnceCell;
use std::path::Path;

/// What:
///  One clone's request writer,
///  made from the slot's record at the first request.
/// Why:
///  The writer names the clone and its GUID,
///  and the record is where both are proved,
///  so the grammar hands in the slot and the writer reads what the command already proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWriter = { commonDir: string; slot: string; writer: OnceCell<Result<LiveTheMountRequest, string>> };
/// ```
pub(crate) struct TheMountRequestFiledWhenAsked<'a> {
    /// The common Git directory whose record home holds the slot's binding.
    common_dir: &'a Path,
    /// The slot the command proved.
    slot: &'a str,
    /// The release writer,
    /// opened once.
    writer: OnceCell<Result<LiveTheMountRequest, String>>,
}

impl<'a> TheMountRequestFiledWhenAsked<'a> {
    /// A writer for one slot whose record has not been read yet.
    pub(crate) fn for_the_slot(
        common_dir: &'a Path,
        slot: &'a str,
    ) -> TheMountRequestFiledWhenAsked<'a> {
        return TheMountRequestFiledWhenAsked {
            common_dir,
            slot,
            writer: OnceCell::new(),
        };
    }

    /// The release writer for the clone this slot's record names.
    fn the_writer(&self) -> Result<&LiveTheMountRequest, String> {
        if self.writer.get().is_none() {
            let opened: Result<LiveTheMountRequest, String> = self.open_the_writer();
            let _ = self.writer.set(opened);
        }
        return match self.writer.get() {
            Some(Ok(writer)) => Ok(writer),
            Some(Err(said)) => Err(said.clone()),
            None => unreachable!("the writer was set just above"),
        };
    }

    /// Read the slot's record and open the release writer for the clone it names.
    fn open_the_writer(&self) -> Result<LiveTheMountRequest, String> {
        let recorded: RecordedBinding = match read_the_recorded_binding(self.common_dir, self.slot)
        {
            Ok(recorded) => recorded,
            Err(stop) => return Err(stop.message()),
        };
        return match LiveTheMountRequest::open(
            self.common_dir,
            recorded.clone_dataset.as_str(),
            recorded.clone_guid,
        ) {
            Ok(writer) => Ok(writer),
            Err(refusal) => Err(refusal.message()),
        };
    }
}

impl TheMountRequest for TheMountRequestFiledWhenAsked<'_> {
    fn request_the_mount(
        &self,
        intent: &MountIntent,
    ) -> Result<MountAnswer, CancelRefusal> {
        let writer: &LiveTheMountRequest = match self.the_writer() {
            Ok(writer) => writer,
            Err(said) => {
                return Err(CancelRefusal::TheMountRequestCouldNotBeWritten {
                    said,
                });
            }
        };
        return writer.request_the_mount(intent);
    }
}

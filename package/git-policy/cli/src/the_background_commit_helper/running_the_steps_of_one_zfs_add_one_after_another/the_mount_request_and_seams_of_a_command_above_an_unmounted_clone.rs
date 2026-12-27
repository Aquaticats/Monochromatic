//! What:
//!  The live seams a command in the folder of an unmounted clone asks:
//!  taking the slot's claim,
//!  writing the mount request and looking at the mount while waiting,
//!  and listing files in the bare folder.
//! Why:
//!  The decision stays in `refusing_a_command_above_an_unmounted_clone.rs`,
//!  and the machine calls live here so the decision stays under the file-size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seams = new LiveTheUnmountedClone();
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    BusyOwner,
    ClaimOutcome,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    the_mount_at,
    wait_for_the_mount,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
    open_or_create_home,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::the_reversing_intent;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names_up_to,
    open_folder,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What asking for the mount back came to.
/// Why:
///  A command that finds another command's claim waits for the mount without writing a request,
///  and a command that finds a live removal does not write over its request either.
#[derive(Debug)]
pub(super) enum MountBack {
    /// The clone is mounted at its slot now.
    Mounted,
    /// Another live process holds the slot's claim.
    ClaimHeldByAnother(BusyOwner),
    /// The request was made and the mount did not come back within the wait.
    Failed(String),
}

/// What:
///  The machine answers this rule reads.
/// Why:
///  A control shows every branch without a pool,
///  a mount table or a claim file,
///  and the release reads the same seams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface UnmountedCloneSeams { mountStands; liveOwner; requestMountBack; enterMounted }
/// ```
pub(super) trait UnmountedCloneSeams {
    /// The device of the clone's own mount at the slot,
    /// when it stands there.
    fn mount_device(
        &self,
        slot_path: &Path,
        clone_dataset: &str,
    ) -> Result<Option<u64>, String>;
    /// Whether this process's working folder is already on that mounted device.
    fn process_is_in_mounted_tree(
        &self,
        process_start: &Path,
        mounted_device: u64,
    ) -> Result<bool, String>;
    /// Ask the root handler for the mount back while holding the slot's claim,
    /// or answer the live owner that holds it.
    fn request_mount_back(
        &self,
        common_dir: &Path,
        slot: &str,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<MountBack, String>;
    /// Wait for another command's mount request to put the clone at its slot,
    /// without writing a request of this command's own.
    fn wait_for_mount_back(
        &self,
        slot_path: &Path,
        record: &BindingRecord,
    ) -> Result<Option<u64>, String>;
    /// Whether the live claim owner is a removal.
    fn holder_is_a_removal(
        &self,
        common_dir: &Path,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<bool, String>;
    /// The entries inside the bare folder besides its `.git` pointer.
    fn files_besides_git(
        &self,
        slot_path: &Path,
    ) -> Result<Option<(Vec<OsString>, bool)>, String>;
    /// Move this process into the mounted worktree so its relative names reach the clone.
    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String>;
}

/// What:
///  The release answers over this machine.
/// Why:
///  One value keeps the trait's live arms together,
///  and the controls never reach them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = new LiveTheUnmountedClone();
/// ```
pub(super) struct LiveTheUnmountedClone;

impl UnmountedCloneSeams for LiveTheUnmountedClone {
    fn mount_device(
        &self,
        slot_path: &Path,
        clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        return the_mount_at(slot_path, clone_dataset)
            .map(|found| return found.map(|mount| return mount.device));
    }

    fn process_is_in_mounted_tree(
        &self,
        _process_start: &Path,
        mounted_device: u64,
    ) -> Result<bool, String> {
        use std::os::unix::fs::MetadataExt as _;
        let here: std::fs::Metadata = std::fs::metadata(".").map_err(|error| {
            return format!("this process's working folder cannot be examined ({error})");
        })?;
        return Ok(here.dev() == mounted_device);
    }

    fn request_mount_back(
        &self,
        common_dir: &Path,
        slot: &str,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<MountBack, String> {
        let home: PathBuf = home_folder(common_dir);
        open_or_create_home(common_dir).map_err(|error| {
            return format!("the slot's claim folder cannot be opened ({error})");
        })?;
        let mut claim = match take_claim(home.as_path(), claim_prefix(slot).as_os_str())
            .map_err(|error| return format!("the slot's claim cannot be taken ({error})"))?
        {
            ClaimOutcome::Held(claim) => claim,
            ClaimOutcome::Busy(owner) => return Ok(MountBack::ClaimHeldByAnother(owner)),
        };
        if let Some(device) = self.mount_device(slot_path, record.clone_dataset.as_str())? {
            let _released = claim.release();
            let _ = device;
            return Ok(MountBack::Mounted);
        }
        let Some(clone_guid) = record.clone_guid else {
            let _released = claim.release();
            return Err(String::from("the record names no clone GUID"));
        };
        let writer: CloneIntentWriter =
            CloneIntentWriter::open(&LiveGate, record.clone_dataset.as_str())
                .map_err(|refusal| return refusal.message())?;
        let intent = the_reversing_intent().map_err(|refusal| return refusal.message())?;
        let recorded_wait: Option<RecordedWait> = RecordedWait::for_intent(
            common_dir,
            record.clone_dataset.as_str(),
            clone_guid,
            &intent,
        );
        if let Err(refusal) = writer.request(&intent) {
            let _released = claim.release();
            return Err(refusal.message());
        }
        let waited = wait_for_the_mount(
            slot_path,
            record.clone_dataset.as_str(),
            |_elapsed: std::time::Duration| {},
        );
        let _released = claim.release();
        return match waited {
            Ok(_mounted) => {
                if let Some(filed) = recorded_wait {
                    filed.answered();
                }
                Ok(MountBack::Mounted)
            }
            Err(reason) => Ok(MountBack::Failed(reason)),
        };
    }

    fn wait_for_mount_back(
        &self,
        slot_path: &Path,
        record: &BindingRecord,
    ) -> Result<Option<u64>, String> {
        return match wait_for_the_mount(
            slot_path,
            record.clone_dataset.as_str(),
            |_elapsed: std::time::Duration| {},
        ) {
            Ok(mounted) => Ok(Some(mounted.mount.device)),
            Err(_no_mount) => Ok(None),
        };
    }

    fn holder_is_a_removal(
        &self,
        common_dir: &Path,
        record: &BindingRecord,
        _slot_path: &Path,
    ) -> Result<bool, String> {
        return match the_plan_naming_the_clone(
            common_dir,
            record.clone_guid,
            record.clone_dataset.as_str(),
        ) {
            Ok(Some(_plan)) => Ok(true),
            Ok(None) => Ok(false),
            Err(_unreadable_plan) => Ok(true),
        };
    }

    fn files_besides_git(
        &self,
        slot_path: &Path,
    ) -> Result<Option<(Vec<OsString>, bool)>, String> {
        let folder: std::fs::File = open_folder(slot_path)
            .map_err(|error| return format!("the slot folder cannot be opened ({error})"))?;
        let (names, more): (Vec<OsString>, bool) =
            entry_names_up_to(&folder, SHARED_PATHS_NAMED)
                .map_err(|error| return format!("the slot folder cannot be listed ({error})"))?;
        let files: Vec<OsString> = names
            .into_iter()
            .filter(|name: &OsString| return name.as_os_str() != OsStr::new(".git"))
            .collect();
        if files.is_empty() && !more {
            return Ok(None);
        }
        return Ok(Some((files, more)));
    }

    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String> {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt as _;
        let path: CString = match CString::new(process_start.as_os_str().as_bytes()) {
            Ok(path) => path,
            Err(_nul) => {
                return Err(format!(
                    "the working folder {} holds a zero byte",
                    process_start.display()
                ));
            }
        };
        // SAFETY: `path` is a NUL-terminated string of this call's own stack and names the folder this process is
        //  already in, now resolved again through the mount; `chdir` reads it and moves only this command's process.
        if unsafe { libc::chdir(path.as_ptr()) } != 0 {
            return Err(format!(
                "the working folder {} could not be entered after the mount ({})",
                process_start.display(),
                std::io::Error::last_os_error()
            ));
        }
        return Ok(());
    }
}

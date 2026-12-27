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
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
    open_or_create_home,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    read_binding_reading,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    ExpectedMount,
    LiveTheMountRequest,
    TheMountRequest,
    the_reversing_intent,
    verify_the_mount_answer,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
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
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Take a plan that witnessed nothing out of effect before the clone's mount goes out.
/// Why:
///  Only the process that holds the slot's claim calls it,
///  after the claim is held and the mount was looked at,
///  before the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeOutTheStandingPlan(commonDir, record);
/// ```
fn take_out_the_standing_plan(
    common_dir: &Path,
    record: &BindingRecord,
) -> Result<(), String> {
    let Some(clone_guid) = record.clone_guid else {
        return Ok(());
    };
    let _outcome = crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::take_out_a_plan_that_witnessed_nothing(common_dir, clone_guid)?;
    return Ok(());
}

/// Whether a freshly read binding record still names the clone the command read before.
/// Why:
///  A removed worktree is gone,
/// and a reused slot can hold another clone;
///  either answer forbids asking root for the old clone.
fn names_the_same_clone(
    recorded: &BindingRecord,
    fresh: &BindingRecord,
) -> bool {
    return fresh.clone_dataset == recorded.clone_dataset
        && fresh.clone_guid == recorded.clone_guid;
}

/// What:
///  What asking for the mount back came to.
/// Why:
///  A command that finds another command's claim waits for the mount without writing a request,
///  and a command that finds a live removal does not write over its request either.
#[derive(Clone, Debug)]
pub(super) enum MountBack {
    /// The clone is mounted at its slot now.
    Mounted,
    /// Another live process holds the slot's claim.
    ClaimHeldByAnother(BusyOwner),
    /// The binding record is gone or names another clone,
    /// so the worktree was removed while the command waited.
    RemovedWhileWaiting,
    /// The request was made and the mount did not come back within the wait.
    Failed(String),
}

/// What:
///  The clock and pause the wait for another command's mount uses.
/// Why:
///  A control measures the wait with its own clock and never sleeps.
pub(super) trait MountWaitClock {
    /// The elapsed time since the wait began,
    /// or a steady reading the control advances.
    fn now(&self) -> Duration;
    /// Pause the wait for the given duration,
    /// or advance a control's clock.
    fn sleep(
        &self,
        duration: Duration,
    );
}

/// What:
///  The release clock over monotonic time.
/// Why:
///  The wait ends at the protocol's bound and pauses between looks.
pub(super) struct LiveMountWaitClock {
    started: Instant,
}

impl LiveMountWaitClock {
    /// A clock whose zero is now.
    pub(super) fn start() -> LiveMountWaitClock {
        return LiveMountWaitClock {
            started: Instant::now(),
        };
    }
}

impl MountWaitClock for LiveMountWaitClock {
    fn now(&self) -> Duration {
        return self.started.elapsed();
    }

    fn sleep(
        &self,
        duration: Duration,
    ) {
        std::thread::sleep(duration);
    }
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
    /// Report in one line what a wait for another command's mount waits for.
    fn note_waiting(
        &self,
        _line: &str,
    ) {
    }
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
        let fresh: BindingRecord = match read_binding_reading(home.as_path(), slot) {
            BindingReading::Record(fresh) => *fresh,
            BindingReading::Absent => {
                let _released = claim.release();
                return Ok(MountBack::RemovedWhileWaiting);
            }
            BindingReading::Unreadable {
                reason,
            } => {
                let _released = claim.release();
                return Ok(MountBack::Failed(reason));
            }
        };
        if !names_the_same_clone(record, &fresh) {
            let _released = claim.release();
            return Ok(MountBack::RemovedWhileWaiting);
        }
        if self
            .mount_device(slot_path, fresh.clone_dataset.as_str())?
            .is_some()
        {
            let _released = claim.release();
            return Ok(MountBack::Mounted);
        }
        if let Err(reason) = take_out_the_standing_plan(common_dir, &fresh) {
            let _released = claim.release();
            return Ok(MountBack::Failed(reason));
        }
        let Some(clone_guid) = fresh.clone_guid else {
            let _released = claim.release();
            return Err(String::from("the record names no clone GUID"));
        };
        let request: LiveTheMountRequest =
            match LiveTheMountRequest::open(common_dir, fresh.clone_dataset.as_str(), clone_guid) {
                Ok(request) => request,
                Err(refusal) => {
                    let _released = claim.release();
                    return Ok(MountBack::Failed(refusal.message()));
                }
            };
        let intent = match the_reversing_intent() {
            Ok(intent) => intent,
            Err(refusal) => {
                let _released = claim.release();
                return Ok(MountBack::Failed(refusal.message()));
            }
        };
        let answer = match request.request_the_mount(&intent) {
            Ok(answer) => answer,
            Err(refusal) => {
                let _released = claim.release();
                return Ok(MountBack::Failed(refusal.message()));
            }
        };
        let expected: ExpectedMount = ExpectedMount {
            clone_guid,
            clone_dataset: fresh.clone_dataset.clone(),
            slot_path: slot_path.to_path_buf(),
            nonce: intent.nonce,
        };
        let verified = verify_the_mount_answer(&answer, &expected);
        let _released = claim.release();
        return match verified {
            Ok(_proof) => Ok(MountBack::Mounted),
            Err(refusal) => Ok(MountBack::Failed(refusal.message())),
        };
    }

    fn note_waiting(
        &self,
        line: &str,
    ) {
        warn("unmountedCloneWait", line);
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

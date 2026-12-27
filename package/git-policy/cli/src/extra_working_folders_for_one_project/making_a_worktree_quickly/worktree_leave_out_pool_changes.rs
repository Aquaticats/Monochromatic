//! What:
//!  The pool's difference between two snapshots:
//!  its requests through the device,
//!  and the share of one walk's recorded time an add may spend asking.
//! Why:
//!  `ZFS_IOC_DIFF` answers object-number ranges only,
//!  so the request half asks the kernel for the ranges and the object facts,
//!  and the record half turns those answers into changed paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const live = LiveTwoSnapshots.open(earlier, later);
//! const records = live.differenceRecordsDetailed();
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::ObjectIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    ASKING_SHARE_DENOMINATOR,
    ASKING_SHARE_NUMERATOR,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DiffRecord,
    ObjectsOfTwoSnapshots,
    PoolObjectFacts,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_change_records::parse_difference_records;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::DifferenceRefusal;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    CommandBuffer,
    DEVICE_PATH,
};
use std::fs::File;
use std::io::{
    Read as _,
    Seek as _,
    SeekFrom,
};
use std::os::fd::{
    AsRawFd as _,
    FromRawFd as _,
};

/// The request that lists what one snapshot holds that an earlier one does not.
/// From OpenZFS 2.4 `include/sys/fs/zfs.h`'s `'Z' << 8` numbering.
const ZFS_IOC_DIFF: libc::c_ulong = 0x5a36;

/// The request that answers one object's path,
/// generation,
/// mode and change time.
const ZFS_IOC_OBJ_TO_STATS: libc::c_ulong = 0x5a38;

/// The request that finds the next allocated object after `zc_obj` in a snapshot.
const ZFS_IOC_NEXT_OBJ: libc::c_ulong = 0x5a35;

/// How many object-fact requests one live pool sends at once.
/// Why:
///  the walk reads folders with eight workers (`WALK_MAX_WORKERS`),
///  and one request on a busy pool cost 2.2 ms at the median on 2026-12-26;
///  eight requests overlap that wait without adding more threads than the walk itself uses.
pub(crate) const POOL_ASK_WORKERS: usize = 8;

/// The milliseconds of asking allowed for a list whose walk took `walk_ms`.
pub(crate) fn asking_budget_ms(walk_ms: u64) -> u64 {
    let product: u128 = u128::from(walk_ms).saturating_mul(u128::from(ASKING_SHARE_NUMERATOR));
    return u64::try_from(product / u128::from(ASKING_SHARE_DENOMINATOR)).unwrap_or(u64::MAX);
}

/// Open the kernel's ZFS device for reading and writing.
fn open_device() -> Result<File, String> {
    return match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(DEVICE_PATH)
    {
        Ok(file) => Ok(file),
        Err(error) => Err(format!("{DEVICE_PATH} cannot be opened ({error})")),
    };
}

/// Copy a name into a request field,
/// keeping the zero byte that ends it.
fn put_name(
    field: &mut [u8],
    name: &str,
) -> Result<(), String> {
    if name.len() >= field.len() {
        return Err(format!("the name `{name}` is too long for a request"));
    }
    field[..name.len()].copy_from_slice(name.as_bytes());
    return Ok(());
}

/// Send one request to the device.
fn send(
    device: &File,
    request: libc::c_ulong,
    command: &mut CommandBuffer,
) -> Result<(), std::io::Error> {
    // SAFETY: the address is of a whole `zfs_cmd_t` this call borrows mutably; every pointer field stays zero.
    let answer: libc::c_int = unsafe {
        libc::ioctl(
            device.as_raw_fd(),
            request,
            command.as_mut_abi_address() as *mut libc::c_void,
        )
    };
    if answer != 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// Ask one object's facts through one opened device.
fn ask_facts(
    device: &File,
    snapshot: &str,
    object: u64,
) -> Result<Option<PoolObjectFacts>, String> {
    let mut command: CommandBuffer = CommandBuffer::new();
    put_name(&mut command.command_mut().zc_name, snapshot)?;
    command.command_mut().zc_obj = object;
    let answered: Result<(), std::io::Error> = send(device, ZFS_IOC_OBJ_TO_STATS, &mut command);
    let changed_at: [u64; 2] = command.command().zc_stat.zs_ctime;
    if changed_at == [0, 0] {
        return match answered {
            Err(error) if matches!(error.raw_os_error(), Some(libc::ENOENT | libc::EOPNOTSUPP)) => {
                Ok(None)
            }
            Err(error) => Err(format!(
                "the pool cannot say what object {object} is ({error})"
            )),
            Ok(()) => Err(format!(
                "the pool answered no change time for object {object}"
            )),
        };
    }
    if let Err(error) = answered {
        return Err(format!(
            "the pool cannot say what object {object} is ({error})"
        ));
    }
    let path: Vec<u8> = command.command().value().into_bytes();
    return Ok(Some(PoolObjectFacts {
        path,
        changed_at,
        identity: ObjectIdentity {
            object,
            generation: command.command().zc_stat.zs_gen,
            mode: u32::try_from(command.command().zc_stat.zs_mode).unwrap_or(u32::MAX),
        },
    }));
}

/// The live answers of two snapshots through `/dev/zfs`.
pub struct LiveTwoSnapshots {
    /// The handle the requests go to.
    device: File,
    /// The earlier snapshot's full name.
    earlier: String,
    /// The later snapshot's full name.
    later: String,
}

impl LiveTwoSnapshots {
    /// Open the device for two named snapshots of one dataset.
    pub fn open(
        earlier: &str,
        later: &str,
    ) -> Result<LiveTwoSnapshots, String> {
        return Ok(LiveTwoSnapshots {
            device: open_device()?,
            earlier: String::from(earlier),
            later: String::from(later),
        });
    }

    /// Ask the pool for the range records between the two snapshots.
    /// Why:
    ///  The kernel writes records into a file in memory;
    /// reading them costs one request and one read.
    pub fn difference_records(&self) -> Result<(Vec<DiffRecord>, DifferenceWork), String> {
        return match self.difference_records_detailed() {
            Ok(found) => Ok(found),
            Err(refusal) => Err(match refusal {
                DifferenceRefusal::PermissionDenied(said) | DifferenceRefusal::Other(said) => said,
            }),
        };
    }

    /// The same request,
    /// keeping a missing `diff` permission apart from other refusals.
    pub(crate) fn difference_records_detailed(
        &self
    ) -> Result<(Vec<DiffRecord>, DifferenceWork), DifferenceRefusal> {
        // SAFETY: the name is a NUL-terminated literal and the flags ask only for closing on exec.
        let raw: libc::c_int =
            unsafe { libc::memfd_create(c"cli-git-leave-outs-diff".as_ptr(), libc::MFD_CLOEXEC) };
        if raw < 0 {
            return Err(DifferenceRefusal::Other(format!(
                "no file in memory can be made for the pool's answer ({})",
                std::io::Error::last_os_error()
            )));
        }
        // SAFETY: the successful `memfd_create` returned a descriptor nothing else owns yet.
        let mut answer: File = unsafe { File::from_raw_fd(raw) };
        let mut command: CommandBuffer = CommandBuffer::new();
        if let Err(error) = put_name(&mut command.command_mut().zc_name, self.later.as_str()) {
            return Err(DifferenceRefusal::Other(error));
        }
        if let Err(error) = put_name(&mut command.command_mut().zc_value, self.earlier.as_str()) {
            return Err(DifferenceRefusal::Other(error));
        }
        // A descriptor the kernel gave is never negative.
        command.command_mut().zc_cookie = answer.as_raw_fd() as u64;
        if let Err(error) = send(&self.device, ZFS_IOC_DIFF, &mut command) {
            let said: String =
                format!("the pool cannot say what changed between the snapshots ({error})");
            if error.raw_os_error() == Some(libc::EPERM) {
                return Err(DifferenceRefusal::PermissionDenied(said));
            }
            return Err(DifferenceRefusal::Other(said));
        }
        let _start: u64 = match answer.seek(SeekFrom::Start(0)) {
            Ok(at) => at,
            Err(error) => {
                return Err(DifferenceRefusal::Other(format!(
                    "the pool's answer cannot be read ({error})"
                )));
            }
        };
        let mut bytes: Vec<u8> = Vec::new();
        if let Err(error) = answer.read_to_end(&mut bytes) {
            return Err(DifferenceRefusal::Other(format!(
                "the pool's answer cannot be read ({error})"
            )));
        }
        let records: Vec<DiffRecord> = match parse_difference_records(bytes.as_slice()) {
            Ok(records) => records,
            Err(reason) => return Err(DifferenceRefusal::Other(reason)),
        };
        return Ok((
            records,
            DifferenceWork {
                pool_requests: 1,
                bytes_read: bytes.len(),
                path_bytes_read: 0,
                objects_asked: 0,
            },
        ));
    }
}

impl LiveTwoSnapshots {
    /// Find the next allocated object after  in the earlier snapshot.
    pub fn earlier_next_object(
        &self,
        after: u64,
    ) -> Result<Option<u64>, String> {
        let mut command: CommandBuffer = CommandBuffer::new();
        put_name(&mut command.command_mut().zc_name, self.earlier.as_str())?;
        command.command_mut().zc_obj = after;
        return match send(&self.device, ZFS_IOC_NEXT_OBJ, &mut command) {
            Ok(()) => Ok(Some(command.command().zc_obj)),
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => Ok(None),
            Err(error) => Err(format!(
                "the pool cannot find the next object after {after} ({error})"
            )),
        };
    }
}

impl ObjectsOfTwoSnapshots for LiveTwoSnapshots {
    fn next_object(
        &mut self,
        later: bool,
        after: u64,
    ) -> Result<Option<u64>, String> {
        if later {
            return Err(String::from("no next-object walk asks the later snapshot"));
        }
        return self.earlier_next_object(after);
    }

    fn facts(
        &mut self,
        later: bool,
        object: u64,
    ) -> Result<Option<PoolObjectFacts>, String> {
        let snapshot: &str = if later {
            self.later.as_str()
        } else {
            self.earlier.as_str()
        };
        return ask_facts(&self.device, snapshot, object);
    }

    fn facts_many(
        &mut self,
        asks: &[(bool, u64)],
    ) -> Vec<Result<Option<PoolObjectFacts>, String>> {
        return self.facts_many_with_workers(asks, POOL_ASK_WORKERS);
    }
}

impl LiveTwoSnapshots {
    /// Ask many object-fact requests with a stated number of workers.
    /// Why:
    ///  a measurement compares one worker with several on the same pool.
    pub fn facts_many_with_workers(
        &mut self,
        asks: &[(bool, u64)],
        max_workers: usize,
    ) -> Vec<Result<Option<PoolObjectFacts>, String>> {
        if asks.len() <= 1 || max_workers <= 1 {
            return asks
                .iter()
                .map(|&(later, object)| return self.facts(later, object))
                .collect();
        }
        let workers: usize = max_workers.min(asks.len());
        let chunk: usize = asks.len().div_ceil(workers);
        let mut answers: Vec<Result<Option<PoolObjectFacts>, String>> = Vec::new();
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for part in asks.chunks(chunk) {
                let cloned: Result<File, String> = self.device.try_clone().map_err(|error| {
                    return format!("the ZFS device cannot be asked from a worker ({error})");
                });
                let earlier: &str = self.earlier.as_str();
                let later_name: &str = self.later.as_str();
                handles.push(scope.spawn(move || {
                    let device: File = match cloned {
                        Ok(file) => file,
                        Err(reason) => {
                            return part
                                .iter()
                                .map(|_| return Err(reason.clone()))
                                .collect::<Vec<_>>();
                        }
                    };
                    return part
                        .iter()
                        .map(|&(later, object)| {
                            let snapshot: &str = if later { later_name } else { earlier };
                            return ask_facts(&device, snapshot, object);
                        })
                        .collect::<Vec<_>>();
                }));
            }
            for handle in handles {
                match handle.join() {
                    Ok(part_answers) => answers.extend(part_answers),
                    Err(_panicked) => {
                        answers.push(Err(String::from(
                            "a worker asking the pool ended without an answer",
                        )));
                        break;
                    }
                }
            }
        });
        return answers;
    }
}

/// Controls of the pool record parsing and the walk threshold.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_leave_out_pool_changes_tests.rs"]
mod tests;

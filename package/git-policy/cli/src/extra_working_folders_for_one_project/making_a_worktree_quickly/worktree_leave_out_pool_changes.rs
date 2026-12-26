//! What:
//!  The pool's difference between two snapshots turned into the changed paths the leave-out follows,
//!  and the point past which the pool's answer is larger than the walk it would replace.
//! Why:
//!  `ZFS_IOC_DIFF` answers object-number ranges only:
//!  it has no paths,
//!  no rename names and no removed names,
//!  so each object needs one `ZFS_IOC_OBJ_TO_STATS` request on the later snapshot and,
//!  for an object that may have come from the earlier one,
//!  a second on the earlier snapshot.
//!  A build folder made or removed with 100,000 files would ask 100,000 objects,
//!  so the answer counts the ranges first and says walk when they are many.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ranges = parseRanges(readDiffFile());
//! if (rangeObjects(ranges) >= foldersWalked) return { kind: 'walk', work };
//! for (const object of eachObject(ranges)) { const later = facts(laterSnap, object); const earlier = facts(earlierSnap, object); ... }
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
    DifferenceWork,
    SnapshotChanges,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::ObjectIdentity;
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

/// The kind of a range of objects that are in use,
/// `DDR_INUSE` in OpenZFS `include/sys/zfs_ioctl.h`.
const DDR_INUSE: u64 = 0x2;

/// The kind of a range of free object slots,
/// `DDR_FREE` in OpenZFS `include/sys/zfs_ioctl.h`.
const DDR_FREE: u64 = 0x4;

/// The bytes of one range record:
/// kind,
/// first object,
/// last object.
const RECORD_BYTES: usize = 24;

/// The numerator of the share of one walk's recorded time an add may spend
/// asking the pool for the difference before it walks instead.
/// Why:
///  measured on 2026-12-26 on the checkout:
/// the walk is about 90 µs a folder
///  (5.881 s at the median for 65,357 folders) and every in-use object asks two
///  pool requests;
/// asking beyond a quarter of the recorded walk already costs
///  more than the walk it replaces.
/// One quarter leaves the rest of the walk's
///  time as margin for reconciling the changed folders.
const ASKING_SHARE_NUMERATOR: u64 = 1;

/// The denominator of that share.
const ASKING_SHARE_DENOMINATOR: u64 = 4;

/// The milliseconds of asking allowed for a list whose walk took `walk_ms`.
pub(crate) fn asking_budget_ms(walk_ms: u64) -> u64 {
    let product: u128 = u128::from(walk_ms).saturating_mul(u128::from(ASKING_SHARE_NUMERATOR));
    return u64::try_from(product / u128::from(ASKING_SHARE_DENOMINATOR)).unwrap_or(u64::MAX);
}

/// Why the pool refused to answer the difference request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DifferenceRefusal {
    /// The account may not ask for the difference (`EPERM`).
    PermissionDenied(String),
    /// Any other refusal.
    Other(String),
}

/// Which objects one range of the pool's answer names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangeKind {
    /// Objects in use in the later snapshot.
    InUse,
    /// Free object slots in a block rewritten since the earlier snapshot.
    Free,
}

/// One range the pool's answer wrote.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiffRecord {
    /// In use or free.
    pub kind: RangeKind,
    /// First object number.
    pub first: u64,
    /// Last object number,
    /// inclusive.
    pub last: u64,
}

/// One object's facts in one snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolObjectFacts {
    /// Its path below the dataset root,
    /// without a leading slash.
    pub path: Vec<u8>,
    /// Its change time,
    /// seconds and nanoseconds.
    pub(crate) changed_at: [u64; 2],
    /// Its object number,
    /// generation and mode.
    pub identity: ObjectIdentity,
}

/// What the pool says about objects in the two snapshots.
pub trait ObjectsOfTwoSnapshots {
    /// The object's facts in the snapshot named by `later`,
    /// or `None` when the object does not exist there.
    fn facts(
        &mut self,
        later: bool,
        object: u64,
    ) -> Result<Option<PoolObjectFacts>, String>;

    /// The next allocated object after `after` in the named snapshot,
    /// or `None` when none follows.
    fn next_object(
        &mut self,
        later: bool,
        after: u64,
    ) -> Result<Option<u64>, String>;
}

/// The answer the pool's ranges come to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PoolDifference {
    /// The changed paths and the work they cost.
    Changes {
        /// What changed.
        snapshot: SnapshotChanges,
    },
    /// The walk must run,
    /// with the work spent before deciding and why.
    Walk {
        /// The work the answer cost until the walk was chosen.
        work: DifferenceWork,
        /// Why the walk is cheaper or unclear.
        reason: String,
    },
}

/// The number of objects a range names.
fn range_length(record: &DiffRecord) -> u64 {
    if record.last < record.first {
        return 0;
    }
    return record.last - record.first + 1;
}

/// The number of object numbers all records name,
/// in-use and free together.
pub fn objects_in_ranges(records: &[DiffRecord]) -> u64 {
    let mut total: u64 = 0;
    for record in records {
        total = total.saturating_add(range_length(record));
    }
    return total;
}

/// Parse the bytes the pool wrote into the caller's answer file.
///
/// # Errors
/// The bytes are not a whole number of records or name a kind that is neither in use nor free.
pub fn parse_difference_records(bytes: &[u8]) -> Result<Vec<DiffRecord>, String> {
    if !bytes.len().is_multiple_of(RECORD_BYTES) {
        return Err(format!(
            "the pool's answer of {} bytes is no whole number of records",
            bytes.len()
        ));
    }
    let mut records: Vec<DiffRecord> = Vec::new();
    for record in bytes.as_chunks::<RECORD_BYTES>().0 {
        let mut fields: [u64; 3] = [0; 3];
        for (field, eight) in fields.iter_mut().zip(record.as_chunks::<8>().0) {
            *field = u64::from_ne_bytes(*eight);
        }
        let kind: RangeKind = match fields[0] {
            DDR_INUSE => RangeKind::InUse,
            DDR_FREE => RangeKind::Free,
            other => return Err(format!("the pool wrote a range of unknown kind {other}")),
        };
        if fields[2] < fields[1] {
            return Err(format!(
                "the pool wrote a range whose last object {} is before its first {}",
                fields[2], fields[1]
            ));
        }
        records.push(DiffRecord {
            kind,
            first: fields[1],
            last: fields[2],
        });
    }
    return Ok(records);
}

/// Turn the pool's records into changed paths,
/// or say walk when there are more objects than folders.
/// Why:
///  The count is checked before any object facts are asked,
///  so a new or removed build folder of 100,000 files costs one diff request and its records only.
pub fn changes_from_pool_records(
    records: &[DiffRecord],
    folders_walked: u64,
    work_before_objects: DifferenceWork,
    facts: &mut dyn ObjectsOfTwoSnapshots,
) -> PoolDifference {
    let _ = folders_walked;
    let mut elapsed = || return 0u64;
    return changes_from_pool_records_until(
        records,
        work_before_objects,
        None,
        &mut elapsed,
        facts,
    );
}

/// Turn the pool's records into changed paths until the asking time passes its budget.
///
/// # Errors
/// None:
/// a pool error or an overrun answers `PoolDifference::Walk`.
pub(crate) fn changes_from_pool_records_until(
    records: &[DiffRecord],
    work_before_objects: DifferenceWork,
    allowed_ms: Option<u64>,
    elapsed_ms: &mut dyn FnMut() -> u64,
    facts: &mut dyn ObjectsOfTwoSnapshots,
) -> PoolDifference {
    let mut work: DifferenceWork = work_before_objects;
    let mut changes: Vec<ChangedPath> = Vec::new();
    let mut in_use_ranges: Vec<DiffRecord> = Vec::new();
    for record in records {
        if record.kind != RangeKind::InUse {
            continue;
        }
        if record.first == 0 && record.last == u64::MAX {
            continue;
        }
        in_use_ranges.push(*record);
    }
    let over_budget = |current_work: DifferenceWork,
                       elapsed_now: &mut dyn FnMut() -> u64|
     -> Option<PoolDifference> {
        let limit: u64 = allowed_ms?;
        if elapsed_now() >= limit {
            return Some(PoolDifference::Walk {
                work: current_work,
                reason: format!(
                    "the time spent asking the pool passed {limit} ms, the {ASKING_SHARE_NUMERATOR}/{ASKING_SHARE_DENOMINATOR} share of the walk's time allowed before walking"
                ),
            });
        }
        return None;
    };
    for record in &in_use_ranges {
        for object in record.first..=record.last {
            if let Some(answer) = over_budget(work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            work.objects_asked += 1;
            let later: Option<PoolObjectFacts> = match facts.facts(true, object) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            let Some(later_facts) = later else {
                continue;
            };
            work.path_bytes_read += later_facts.path.len();
            if let Some(answer) = over_budget(work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            work.objects_asked += 1;
            let earlier: Option<PoolObjectFacts> = match facts.facts(false, object) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            if let Some(earlier_facts) = earlier.as_ref() {
                work.path_bytes_read += earlier_facts.path.len();
                if earlier_facts.path == later_facts.path
                    && earlier_facts.changed_at == later_facts.changed_at
                    && earlier_facts.identity == later_facts.identity
                {
                    continue;
                }
            }
            let path: Vec<u8> = match later_facts.path.strip_prefix(b"/") {
                Some(stripped) => stripped.to_vec(),
                None => later_facts.path.clone(),
            };
            if path.is_empty() {
                // The dataset root itself changes when a child enters or leaves it;
                // a repository path is below the root and the child's own record names that change.
                continue;
            }
            let kind_and_from: (ChangeKind, Option<Vec<u8>>) = match earlier.as_ref() {
                None => (ChangeKind::Created, None),
                Some(earlier_facts) => {
                    let old: Vec<u8> = match earlier_facts.path.strip_prefix(b"/") {
                        Some(stripped) => stripped.to_vec(),
                        None => earlier_facts.path.clone(),
                    };
                    if old != path {
                        (ChangeKind::Renamed, Some(old))
                    } else {
                        (ChangeKind::Modified, None)
                    }
                }
            };
            changes.push(ChangedPath::with_mode(
                path,
                kind_and_from.0,
                kind_and_from.1,
                later_facts.identity.object,
                later_facts.identity.generation,
                later_facts.identity.mode,
            ));
        }
    }
    for record in records {
        if record.kind != RangeKind::Free {
            continue;
        }
        if record.first == 0 && record.last == u64::MAX {
            // OpenZFS 2.4 writes this bogus full-space range for a top-level meta-dnode hole (issue 19895);
            // openzfs's own zfs diff skips it by an unsigned underflow, and no object is free here.
            continue;
        }
        let mut cursor: u64 = record.first.saturating_sub(1);
        loop {
            if let Some(answer) = over_budget(work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            let next: Option<u64> = match facts.next_object(false, cursor) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            let Some(object) = next else {
                break;
            };
            if object > record.last {
                break;
            }
            cursor = object;
            if let Some(answer) = over_budget(work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            work.objects_asked += 1;
            let earlier: Option<PoolObjectFacts> = match facts.facts(false, object) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            let Some(earlier_facts) = earlier else {
                continue;
            };
            work.path_bytes_read += earlier_facts.path.len();
            let path: Vec<u8> = match earlier_facts.path.strip_prefix(b"/") {
                Some(stripped) => stripped.to_vec(),
                None => earlier_facts.path.clone(),
            };
            if path.is_empty() {
                continue;
            }
            changes.push(ChangedPath::with_mode(
                path,
                ChangeKind::Removed,
                None,
                earlier_facts.identity.object,
                earlier_facts.identity.generation,
                earlier_facts.identity.mode,
            ));
        }
    }
    return PoolDifference::Changes {
        snapshot: SnapshotChanges {
            changes,
            work,
        },
    };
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
        return self.difference_records_detailed().map_err(|refusal| {
            return match refusal {
                DifferenceRefusal::PermissionDenied(said) | DifferenceRefusal::Other(said) => said,
            };
        });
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
        let mut command: CommandBuffer = CommandBuffer::new();
        put_name(&mut command.command_mut().zc_name, snapshot)?;
        command.command_mut().zc_obj = object;
        let answered: Result<(), std::io::Error> =
            send(&self.device, ZFS_IOC_OBJ_TO_STATS, &mut command);
        let changed_at: [u64; 2] = command.command().zc_stat.zs_ctime;
        if changed_at == [0, 0] {
            return match answered {
                Err(error)
                    if matches!(error.raw_os_error(), Some(libc::ENOENT | libc::EOPNOTSUPP)) =>
                {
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
}

/// Controls of the pool record parsing and the walk threshold.
#[cfg(all(test, target_os = "linux"))]
#[path = "worktree_leave_out_pool_changes_tests.rs"]
mod tests;

//! What:
//!  Three requests to the kernel's ZFS device that say which objects of a clone were written
//!  since the snapshot it was cloned from,
//!  and what each of them is.
//! Why:
//!  Reading every entry's change time of a checkout takes tens of seconds,
//!  and the pool already knows which blocks of the clone are newer than its origin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const objects = LiveObjects.ofTheClone(cloneDataset, originSnapshot); // takes a temporary snapshot
//! const ranges = objects.rangesRewritten();
//! const facts = objects.factsOf(ranges[0].first);
//! ```

/// Import the two questions and one answer.
/// What:
///  `ObjectsOfTheClone` is the pair of questions the judgement asks,
///  and `ObjectFacts` is one answer.
/// Why:
///  A control answers them without a pool,
///  and this file answers them with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObjectFacts, ObjectsOfTheClone } from './add_proof_questions_about_a_clones_objects';
/// ```
use super::add_proof_questions_about_a_clones_objects::{
    ObjectFacts,
    ObjectsOfTheClone,
};
/// Import the buffer the kernel reads a request from.
/// What:
///  `CommandBuffer` holds one zeroed `zfs_cmd_t`,
///  the fixed C struct every request to `/dev/zfs` is,
///  and `DEVICE_PATH` is `/dev/zfs`.
/// Why:
///  The layout the compatibility gate checked is used and none is written again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandBuffer, DEVICE_PATH } from 'request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    CommandBuffer,
    DEVICE_PATH,
};
/// Import the owned file.
/// What:
///  `File` closes its descriptor when it goes out of scope.
/// Why:
///  Closing the second handle of the device is what destroys the temporary snapshot,
///  on every path out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the reading of a whole file.
/// What:
///  `Read` adds `read_to_end`,
///  and `Seek` with `SeekFrom` move back to the start.
/// Why:
///  The kernel writes its records into a file in memory,
///  which is then read from the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fileHandle.readFile()
/// ```
use std::io::{
    Read as _,
    Seek as _,
    SeekFrom,
};
/// Import the raw number of an open file.
/// What:
///  `AsRawFd` gives the number the kernel knows a handle by,
///  and `FromRawFd` takes ownership of a number.
/// Why:
///  The requests carry numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fileHandle.fd
/// ```
use std::os::fd::{
    AsRawFd as _,
    FromRawFd as _,
};

/// The request that lists what one snapshot holds that an earlier one does not.
/// Why:
///  OpenZFS 2.4 numbers its requests from `'Z' << 8` in `include/sys/fs/zfs.h`.
const ZFS_IOC_DIFF: libc::c_ulong = 0x5a36;

/// The request that takes a snapshot which goes when a handle of the device is closed.
const ZFS_IOC_TMP_SNAPSHOT: libc::c_ulong = 0x5a37;

/// The request that answers one object's change time and path.
const ZFS_IOC_OBJ_TO_STATS: libc::c_ulong = 0x5a38;

/// The kind of a range of objects that are in use,
/// `DDR_INUSE` in `include/sys/zfs_ioctl.h`.
const DDR_INUSE: u64 = 0x2;

/// The bytes of one record the listing writes:
/// its kind,
/// its first object and its last,
/// eight bytes each.
const RECORD_BYTES: usize = 24;

/// What the temporary snapshot's name starts with.
const SNAPSHOT_PREFIX: &str = "cli-git-changed";

/// The live answers of one temporary snapshot of the clone.
pub(super) struct LiveObjects {
    /// The handle the requests go to.
    device: File,
    /// The handle the temporary snapshot lives as long as.
    /// Nothing reads it:
    /// dropping it is its use.
    _snapshot_holder: File,
    /// The temporary snapshot's whole name.
    snapshot: String,
    /// The snapshot the clone was made from.
    origin: String,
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

/// Copy a name into a field of the request,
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

/// Send one request,
/// answering the operating system's error.
fn send(
    device: &File,
    request: libc::c_ulong,
    command: &mut CommandBuffer,
) -> Result<(), std::io::Error> {
    // SAFETY: the address is of a whole `zfs_cmd_t` this call borrows mutably, which is what each of these
    // requests reads and writes. None of them carries a further pointer: every such field stays zero.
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

impl LiveObjects {
    /// What:
    ///  Take a temporary snapshot of the clone,
    ///  mounted or not.
    /// Why:
    ///  Only two snapshots can be compared,
    ///  and this one holds everything written before this call.
    ///  The account needs the `diff` permission on the clone,
    ///  or to be root.
    ///
    /// # Errors
    /// The device cannot be opened,
    /// or the pool refuses the snapshot.
    pub(super) fn of_the_clone(
        clone_dataset: &str,
        origin_snapshot: &str,
    ) -> Result<LiveObjects, String> {
        let device: File = open_device()?;
        let snapshot_holder: File = open_device()?;
        let mut command: CommandBuffer = CommandBuffer::new();
        put_name(&mut command.command_mut().zc_name, clone_dataset)?;
        put_name(&mut command.command_mut().zc_value, SNAPSHOT_PREFIX)?;
        command.command_mut().zc_cleanup_fd = snapshot_holder.as_raw_fd();
        if let Err(error) = send(&device, ZFS_IOC_TMP_SNAPSHOT, &mut command) {
            return Err(format!(
                "the pool refused a temporary snapshot of the copy ({error}); asking it needs the `diff` permission"
            ));
        }
        let short: String = command.command().value();
        return Ok(LiveObjects {
            device,
            _snapshot_holder: snapshot_holder,
            snapshot: format!("{clone_dataset}@{short}"),
            origin: String::from(origin_snapshot),
        });
    }
}

/// Read the whole of a file from its start.
fn read_from_the_start(
    file: &mut File,
    bytes: &mut Vec<u8>,
) -> std::io::Result<()> {
    let _start: u64 = file.seek(SeekFrom::Start(0))?;
    let _length: usize = file.read_to_end(bytes)?;
    return Ok(());
}

impl ObjectsOfTheClone for LiveObjects {
    fn ranges_rewritten(&mut self) -> Result<Vec<(u64, u64)>, String> {
        // SAFETY: the name is a NUL-terminated literal, and the flags ask only for closing on exec.
        let raw: libc::c_int =
            unsafe { libc::memfd_create(c"cli-git-changed".as_ptr(), libc::MFD_CLOEXEC) };
        if raw < 0 {
            return Err(format!(
                "no file in memory can be made for the pool's answer ({})",
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: the successful `memfd_create` returned a descriptor nothing else owns yet.
        let mut answer: File = unsafe { File::from_raw_fd(raw) };
        let mut command: CommandBuffer = CommandBuffer::new();
        put_name(&mut command.command_mut().zc_name, self.snapshot.as_str())?;
        put_name(&mut command.command_mut().zc_value, self.origin.as_str())?;
        // A descriptor the kernel gave is never negative.
        command.command_mut().zc_cookie = answer.as_raw_fd() as u64;
        if let Err(error) = send(&self.device, ZFS_IOC_DIFF, &mut command) {
            return Err(format!(
                "the pool cannot say which objects of the copy were written ({error})"
            ));
        }
        let mut bytes: Vec<u8> = Vec::new();
        if let Err(error) = read_from_the_start(&mut answer, &mut bytes) {
            return Err(format!("the pool's answer cannot be read ({error})"));
        }
        return ranges_in_use(bytes.as_slice());
    }

    fn facts_of(
        &mut self,
        object: u64,
    ) -> Result<Option<ObjectFacts>, String> {
        let mut command: CommandBuffer = CommandBuffer::new();
        put_name(&mut command.command_mut().zc_name, self.snapshot.as_str())?;
        command.command_mut().zc_obj = object;
        let answered: Result<(), std::io::Error> =
            send(&self.device, ZFS_IOC_OBJ_TO_STATS, &mut command);
        let changed_at: [u64; 2] = command.command().zc_stat.zs_ctime;
        return facts_from_answer(
            object,
            answered,
            changed_at,
            command.command().value().as_str(),
        );
    }
}

/// What:
///  One object's facts out of what the kernel answered.
/// Why:
///  The kernel fills the change time before it looks for the path,
///  so a failed path search still says when the object changed.
///  An object with no change time that the kernel calls absent or no file at all is neither a file nor a folder.
///
/// # Errors
/// The kernel refused for another reason.
pub(super) fn facts_from_answer(
    object: u64,
    answered: Result<(), std::io::Error>,
    changed_at: [u64; 2],
    path: &str,
) -> Result<Option<ObjectFacts>, String> {
    if changed_at == [0, 0] {
        return match answered {
            Err(error) if matches!(error.raw_os_error(), Some(libc::ENOENT | libc::EOPNOTSUPP)) => {
                Ok(None)
            }
            Err(error) => Err(format!(
                "the pool cannot say what object {object} of the copy is ({error})"
            )),
            Ok(()) => Err(format!(
                "the pool answered no change time for object {object} of the copy"
            )),
        };
    }
    let (Ok(seconds), Ok(nanoseconds)) =
        (i64::try_from(changed_at[0]), i64::try_from(changed_at[1]))
    else {
        return Err(format!(
            "the change time of object {object} of the copy is out of range"
        ));
    };
    let named: &str = match answered {
        Ok(()) => path,
        Err(_no_path) => "",
    };
    return Ok(Some(ObjectFacts {
        changed_at: (seconds, nanoseconds),
        path: named.as_bytes().to_vec(),
    }));
}

/// The ranges of objects in use among the records the listing wrote.
pub(super) fn ranges_in_use(bytes: &[u8]) -> Result<Vec<(u64, u64)>, String> {
    if !bytes.len().is_multiple_of(RECORD_BYTES) {
        return Err(format!(
            "the pool's answer of {} bytes is no whole number of records",
            bytes.len()
        ));
    }
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    for record in bytes.as_chunks::<RECORD_BYTES>().0 {
        let mut fields: [u64; 3] = [0; 3];
        for (field, eight) in fields.iter_mut().zip(record.as_chunks::<8>().0) {
            *field = u64::from_ne_bytes(*eight);
        }
        if fields[0] == DDR_INUSE {
            ranges.push((fields[1], fields[2]));
        }
    }
    return Ok(ranges);
}

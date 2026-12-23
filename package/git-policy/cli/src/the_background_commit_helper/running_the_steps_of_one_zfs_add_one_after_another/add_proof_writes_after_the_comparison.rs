//! What:
//!  Watching every folder of an interrupted clone for changes that arrive after the comparison
//!  has looked at the tree and before the clone is unmounted and destroyed.
//! Why:
//!  A person can save a file in the mounted clone while the comparison runs or while a second clone is removed,
//!  and the comparison's walk has already passed that entry.
//!  An inotify watch on every folder of the clone is armed before the comparison begins,
//!  reports a write in a child folder or file through the folder that holds it,
//!  and stays armed through the unmount,
//!  so a check after the unmount sees every change made while the clone was writable.
//!  Kernel unmount and watch-removal events are ignored,
//!  and a queue overflow alone does not hide a change:
//!  a change's event arrives before the unmount detaches the mount,
//!  so it is still in the queue ahead of the unmount events and of any later overflow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = WritesAfterTheComparison.watchEveryFolder(cloneRoot);
//! await compareTheTrees(cloneRoot, freshRoot);
//! await unmountTheClone();
//! const late = watch.whatChangedSinceItWasArmed();
//! if (late) { await remountTheClone(); throw keptTreeLine(late); }
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::SiblingMetadata;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::collections::HashMap;
use std::ffi::{
    CString,
    OsString,
};
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The inotify events that say a folder or a file in it changed.
/// Why:
///  The mask asks only for changes of content or metadata,
///  so reads,
///  access-time updates and opens never enter the queue,
///  while creating,
///  deleting,
///  moving,
///  writing,
///  truncating,
///  changing metadata and closing a writable file all do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGES = IN_MODIFY | IN_ATTRIB | IN_CLOSE_WRITE | IN_MOVED_FROM | IN_MOVED_TO | IN_CREATE | IN_DELETE | IN_DELETE_SELF | IN_MOVE_SELF;
/// ```
const CHANGES_THIS_WATCH_REPORTS: u32 = libc::IN_MODIFY
    | libc::IN_ATTRIB
    | libc::IN_CLOSE_WRITE
    | libc::IN_MOVED_FROM
    | libc::IN_MOVED_TO
    | libc::IN_CREATE
    | libc::IN_DELETE
    | libc::IN_DELETE_SELF
    | libc::IN_MOVE_SELF;

/// The bytes of one inotify event before its possibly empty name.
/// Why:
///  `libc::inotify_event` holds four 32-bit fields on Linux,
///  and the struct's layout is the one the kernel writes into the read buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_HEADER_BYTES = 16;
/// ```
const EVENT_HEADER_BYTES: usize = std::mem::size_of::<libc::inotify_event>();

/// The bytes one read takes out of the inotify queue.
/// Why:
///  A watch queue holds several events per read,
///  and one buffer drained repeatedly is cheaper than one read syscall for each event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_READ_BYTES = 64 * 1024;
/// ```
const EVENT_READ_BYTES: usize = 64 * 1024;

/// What:
///  One change that arrived in the clone after the watch was armed.
/// Why:
///  The kept-tree sentence names the path when the event has one,
///  and otherwise names the reason,
///  so a person learns what kept the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LateChange = { path?: string; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LateChange {
    /// The path below the clone root that changed,
    /// or nothing when the clone root itself changed.
    pub(crate) path: Option<Vec<u8>>,
    /// The phrase the kept-tree sentence prints in parentheses.
    pub(crate) why: String,
}

/// What:
///  An inotify descriptor with a watch on every folder of one clone.
/// Why:
///  The comparison walks the clone without writing it,
///  so only a change after its watch was added can be missed by a later comparison walk;
///  the watch stays alive across the unmount,
///  and checking it after the unmount covers every write made while the clone was mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WritesAfterTheComparison { descriptor; foldersByWatch: Map<number, string>; }
/// ```
pub(crate) struct WritesAfterTheComparison {
    /// The inotify descriptor.
    /// Closing it removes every watch.
    descriptor: OwnedFd,
    /// The relative path of each watched folder,
    /// keyed by its watch descriptor.
    folders_by_watch: HashMap<i32, Vec<u8>>,
}

/// What:
///  Whether one byte is the NUL that ends an event's name.
/// Why:
///  A named function replaces a closure the crate's closure lint refuses where no variable is captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZeroByte(byte: number): boolean { return byte === 0; }
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  Read one native-endian 32-bit field of an inotify event.
/// Why:
///  The event buffer is a byte slice,
///  and reading fixed bytes avoids an unaligned cast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fieldAt(buffer: Uint8Array, offset: number): number {
///   return new DataView(buffer.buffer).getUint32(offset, true);
/// }
/// ```
fn field_at(
    buffer: &[u8],
    at: usize,
) -> u32 {
    let bytes: [u8; 4] = [buffer[at], buffer[at + 1], buffer[at + 2], buffer[at + 3]];
    return u32::from_ne_bytes(bytes);
}

/// What:
///  The clone-relative path an event names,
///  or nothing when the clone root itself is the changed object.
/// Why:
///  Events for a change to a child carry its name beside the parent's watch descriptor,
///  while an event for a folder itself carries an empty name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventPath(parent: string, name: string): string | undefined {
///   if (name === '') return parent === '' ? undefined : parent;
///   return parent === '' ? name : `${parent}/${name}`;
/// }
/// ```
fn event_path(
    parent: &[u8],
    name: &[u8],
) -> Option<Vec<u8>> {
    if name.is_empty() {
        return match parent.is_empty() {
            true => None,
            false => Some(parent.to_vec()),
        };
    }
    let mut joined: Vec<u8> = parent.to_vec();
    if !joined.is_empty() {
        joined.push(b'/');
    }
    joined.extend_from_slice(name);
    return Some(joined);
}

/// What:
///  The plain verb an event's mask gives for the kept-tree sentence.
/// Why:
///  A person reads what happened to the path rather than a hexadecimal mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeWords(mask: number): string {
///   if (mask & (IN_CREATE)) return 'was created';
///   if (mask & (IN_DELETE | IN_DELETE_SELF)) return 'was deleted';
///   if (mask & (IN_MOVED_FROM | IN_MOVED_TO | IN_MOVE_SELF)) return 'was moved';
///   if (mask & IN_ATTRIB) return 'had its metadata changed';
///   return 'was written';
/// }
/// ```
fn change_words(mask: u32) -> &'static str {
    if mask & libc::IN_CREATE != 0 {
        return "was created";
    }
    if mask & (libc::IN_DELETE | libc::IN_DELETE_SELF) != 0 {
        return "was deleted";
    }
    if mask & (libc::IN_MOVED_FROM | libc::IN_MOVED_TO | libc::IN_MOVE_SELF) != 0 {
        return "was moved";
    }
    if mask & libc::IN_ATTRIB != 0 {
        return "had its metadata changed";
    }
    return "was written";
}

/// What:
///  The kept sentence's reason for one event.
/// Why:
///  The sentence must name the path when the event has one and the reason when it has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeReason(path: string | undefined, mask: number): string {
///   const verb = changeWords(mask);
///   return path === undefined
///     ? `the clone root ${verb} after the comparison began`
///     : `\`${path}\` ${verb} after the comparison began`;
/// }
/// ```
fn change_reason(
    path: Option<&[u8]>,
    mask: u32,
) -> String {
    let verb: &str = change_words(mask);
    return match path {
        Some(named) => format!(
            "`{}` {verb} after the comparison began",
            String::from_utf8_lossy(named)
        ),
        None => format!("the clone root {verb} after the comparison began"),
    };
}

impl WritesAfterTheComparison {
    /// What:
    ///  Arm a watch on the clone root and on every folder below it.
    /// Why:
    ///  A directory watch reports a write to a file directly inside it,
    ///  and watching every folder means no entry's later change can escape notice.
    ///  Watches are added before the comparison walks the tree,
    ///  so a change before a folder's watch is visible to that walk
    ///  and a change after it is queued by this watch.
    ///
    /// # Errors
    /// The clone root or a folder below it cannot be opened or watched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function watchEveryFolder(root: string): WritesAfterTheComparison;
    /// ```
    pub(crate) fn watch_every_folder(root: &Path) -> Result<WritesAfterTheComparison, String> {
        let root_file: std::fs::File = match open_root(root) {
            Ok(file) => file,
            Err(error) => {
                return Err(format!(
                    "the clone folder {} cannot be opened for its write watch ({error})",
                    root.display()
                ));
            }
        };
        let mut chain: DirectoryChain = match DirectoryChain::new(&root_file) {
            Ok(chain) => chain,
            Err(error) => {
                return Err(format!(
                    "the clone folder {} cannot be inspected for its write watch ({error})",
                    root.display()
                ));
            }
        };
        // SAFETY: `inotify_init1` takes flags only and returns a descriptor this process owns.
        let raw_descriptor: libc::c_int =
            unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if raw_descriptor < 0 {
            return Err(format!(
                "the write watch on the clone folder {} cannot be made ({})",
                root.display(),
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: the successful `inotify_init1` returned a descriptor nothing else owns yet.
        let descriptor: OwnedFd = unsafe { OwnedFd::from_raw_fd(raw_descriptor) };
        let mut folders_by_watch: HashMap<i32, Vec<u8>> = HashMap::new();
        let mut pending: Vec<PathBuf> = vec![PathBuf::new()];
        while let Some(mut relative) = pending.pop() {
            let components: Vec<OsString> = relative.iter().map(OsString::from).collect();
            let folder: &std::fs::File = match chain.directory(components.as_slice()) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the clone folder {} cannot be opened for its write watch ({error})",
                        root.join(relative.as_path()).display()
                    ));
                }
            };
            let folder_name: String = format!("/proc/self/fd/{}", folder.as_raw_fd());
            let c_name: CString = match CString::new(folder_name.as_str()) {
                Ok(named) => named,
                Err(_interior_nul) => {
                    return Err(format!(
                        "the clone folder {} cannot be named for its write watch",
                        root.join(relative.as_path()).display()
                    ));
                }
            };
            // SAFETY: `c_name` is a NUL-terminated string that outlives the call and the descriptor is this watch's own.
            let watch: libc::c_int = unsafe {
                libc::inotify_add_watch(
                    descriptor.as_raw_fd(),
                    c_name.as_ptr(),
                    CHANGES_THIS_WATCH_REPORTS,
                )
            };
            if watch < 0 {
                return Err(format!(
                    "the clone folder {} cannot be watched for writes after the comparison ({})",
                    root.join(relative.as_path()).display(),
                    std::io::Error::last_os_error()
                ));
            }
            folders_by_watch.insert(watch, relative.as_os_str().as_bytes().to_vec());
            let names: Vec<OsString> = match entry_names(folder) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the clone folder {} cannot be listed for its write watch ({error})",
                        root.join(relative.as_path()).display()
                    ));
                }
            };
            let mut siblings: SiblingMetadata = SiblingMetadata::new(folder);
            for name in names {
                let metadata: std::fs::Metadata = match siblings.read(name.as_os_str()) {
                    Ok(found) => found,
                    Err(error) => {
                        return Err(format!(
                            "the clone entry {} cannot be read for its write watch ({error})",
                            root.join(relative.join(name.as_os_str()).as_path())
                                .display()
                        ));
                    }
                };
                if metadata.is_dir() {
                    relative.push(&name);
                    pending.push(relative.clone());
                    relative.pop();
                }
            }
        }
        return Ok(WritesAfterTheComparison {
            descriptor,
            folders_by_watch,
        });
    }

    /// What:
    ///  Every change queued since the watch was armed,
    ///  or nothing when the watched folders did not change.
    /// Why:
    ///  The caller asks this after the clone is unmounted and before it destroys the clone.
    ///  The unmount makes the kernel queue `IN_UNMOUNT` and `IN_IGNORED` for every watch;
    ///  those are ignored because they report the unmount itself.
    ///  A `IN_Q_OVERFLOW` alone is ignored because a change made before the unmount is queued before the unmount events:
    ///  the queue keeps the first events and drops later ones,
    ///  so a change is still named among the events that filled the queue,
    ///  while the unmount's own events fill it on an untouched clone.
    ///
    /// # Errors
    /// The inotify queue cannot be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function whatChangedSinceItWasArmed(): LateChange | undefined;
    /// ```
    pub(crate) fn what_changed_since_it_was_armed(&self) -> Result<Option<LateChange>, String> {
        let mut buffer: Vec<u8> = vec![0; EVENT_READ_BYTES];
        loop {
            // SAFETY: the buffer is valid for its length and the descriptor is this watch's own.
            let read: isize = unsafe {
                libc::read(
                    self.descriptor.as_raw_fd(),
                    buffer.as_mut_ptr().cast(),
                    buffer.len(),
                )
            };
            if read < 0 {
                let error: std::io::Error = std::io::Error::last_os_error();
                if error.kind() == std::io::ErrorKind::WouldBlock {
                    return Ok(None);
                }
                return Err(format!(
                    "the write watch on the clone cannot be read after its unmount ({error})"
                ));
            }
            let count: usize = read as usize;
            if count == 0 {
                return Ok(None);
            }
            let mut at: usize = 0;
            while at + EVENT_HEADER_BYTES <= count {
                let watch: i32 = field_at(buffer.as_slice(), at) as i32;
                let mask: u32 = field_at(buffer.as_slice(), at + 4);
                let name_length: usize =
                    usize::try_from(field_at(buffer.as_slice(), at + 12)).unwrap_or(usize::MAX);
                let name_start: usize = at + EVENT_HEADER_BYTES;
                let name_end: usize = name_start.saturating_add(name_length).min(count);
                let raw_name: &[u8] = &buffer[name_start..name_end];
                let name: &[u8] = raw_name.split(is_zero_byte).next().unwrap_or(&[]);
                if mask & CHANGES_THIS_WATCH_REPORTS != 0 {
                    let parent: &[u8] = match self.folders_by_watch.get(&watch) {
                        Some(found) => found.as_slice(),
                        None => &[],
                    };
                    let path: Option<Vec<u8>> = event_path(parent, name);
                    let why: String = change_reason(path.as_deref(), mask);
                    return Ok(Some(LateChange {
                        path,
                        why,
                    }));
                }
                at = name_start.saturating_add(name_length);
            }
        }
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_writes_after_the_comparison_tests.rs"]
mod tests;

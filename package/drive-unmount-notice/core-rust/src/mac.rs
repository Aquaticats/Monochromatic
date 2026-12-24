//! macOS:
//! DiskArbitration asks before it unmounts or ejects and waits for the answer.
//! A forced unmount ignores the answer,
//! and a pulled cable is only told afterwards.
//! There is no word that an approved unmount failed,
//! so a drive still mounted after a quiet while
//! counts as not leaving.
//! Nothing here opens a file or folder on the drive:
//! `statfs` and the arbitration service hold nothing.

/// Import the declared system functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as system from './mac_frameworks.ts';
/// ```
use crate::mac_frameworks as system;
/// Import what a caller is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Notice } from './notice.ts';
/// ```
use crate::notice::Notice;
/// Import the record of the watched drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watched, RETRY_QUIET } from './state.ts';
/// ```
use crate::state::{
    RETRY_QUIET,
    Watched,
};
/// Import C text and untyped pointers.
/// What:
///     `CStr` is borrowed C text ending in a zero byte,
/// `CString` owned.
/// Why:
///     The system speaks C.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CString = string;
/// ```
use std::ffi::{
    CStr,
    CString,
    c_void,
};
/// Import paths made of raw bytes.
/// What:
///     `OsStrExt` converts between bytes and paths on Unix.
/// Why:
///     A path is any bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(path);
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the queue between threads and the lock.
/// What:
///     `Mutex<T>` is a value one thread at a time may touch.
/// Why:
///     The system's call backs and the timer thread share the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let state: State;
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    mpsc::{
        self,
        RecvTimeoutError,
        Sender,
    },
};
/// Import points and lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What the call backs know.
struct State {
    /// The record of the drive.
    watched: Watched,
    /// Device name of the volume,
    /// such as `disk4s1`;
    /// it may change at a replug.
    device: String,
    /// The volume's UUID object,
    /// or null;
    /// it survives a replug.
    uuid: system::Ref,
}

/// What:
///     `unsafe impl Send` promises the value may move to another thread.
/// Why:
///     The UUID pointer hides that from the compiler;
///     a CoreFoundation object may be used from any thread,
///     and the lock lets one at a time.
unsafe impl Send for State {}

/// What every call back is given.
struct Shared {
    /// The record,
    /// behind its lock.
    state: Mutex<State>,
    /// Wakes the timer thread after a question.
    wake: Sender<()>,
}

/// What:
///     `lock` waits for the record.
///     It fails only if a thread died holding it;
///     `unwrap_or_else`
///     then takes the record anyway.
/// Why:
///     A call back must not end the program.
fn locked(shared: &Shared) -> MutexGuard<'_, State> {
    return shared
        .state
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// The device name of a disk,
/// empty when it has none.
fn device_of(disk: system::Ref) -> String {
    // What: `unsafe` marks a call the compiler cannot check. The pointer is checked for null before use.
    // Why: C gives no other way to say "there is none".
    unsafe {
        let name = system::DADiskGetBSDName(disk);
        if name.is_null() {
            return String::new();
        }
        return CStr::from_ptr(name).to_string_lossy().into_owned();
    }
}

/// The mount point and the UUID object a disk's description holds.
/// The UUID comes with one reference the caller owns.
fn described(disk: system::Ref) -> (Option<PathBuf>, system::Ref) {
    unsafe {
        let description = system::DADiskCopyDescription(disk);
        if description.is_null() {
            return (None, std::ptr::null());
        }
        let url =
            system::CFDictionaryGetValue(description, system::kDADiskDescriptionVolumePathKey);
        let mut mount_point = None;
        // What: `[0u8; 1024]` is 1024 zero bytes on the stack; C's own limit for a path on macOS.
        // Why: the system writes the path into it.
        let mut bytes = [0u8; libc::PATH_MAX as usize];
        if !url.is_null()
            && system::CFURLGetFileSystemRepresentation(
                url,
                1,
                bytes.as_mut_ptr(),
                bytes.len() as isize,
            ) != 0
            && let Ok(text) = CStr::from_bytes_until_nul(&bytes)
        {
            mount_point = Some(PathBuf::from(std::ffi::OsStr::from_bytes(text.to_bytes())));
        }
        let uuid =
            system::CFDictionaryGetValue(description, system::kDADiskDescriptionVolumeUUIDKey);
        if !uuid.is_null() {
            system::CFRetain(uuid);
        }
        system::CFRelease(description);
        return (mount_point, uuid);
    }
}

/// Ask the caller to close,
/// when `concerns` says this disk takes the watched volume with it.
fn approve(
    context: *mut c_void,
    concerns: impl FnOnce(&State) -> bool,
) -> system::Ref {
    // What: `&*(context as *const Shared)` reads the untyped pointer back as the record it was made from.
    // Why: the record lives as long as call backs can run; see `Drop for Session`.
    let shared = unsafe { &*(context as *const Shared) };
    let mut state = locked(shared);
    if concerns(&state) {
        // This blocks the system's question until the answer or the deadline.
        state.watched.removal_asked(true);
        state
            .watched
            .expect_gone_within(RETRY_QUIET, Instant::now());
        if shared.wake.send(()).is_err() {
            tracing::warn!(tag = "driveUnmountNotice", "the timer thread is gone");
        }
    }
    // Null agrees. This crate never refuses.
    return std::ptr::null();
}

/// Asked before a volume is unmounted.
extern "C" fn before_unmount(
    disk: system::Ref,
    context: *mut c_void,
) -> system::Ref {
    let device = device_of(disk);
    return approve(context, |state| return state.device == device);
}

/// Asked before a whole device is ejected.
extern "C" fn before_eject(
    disk: system::Ref,
    context: *mut c_void,
) -> system::Ref {
    let ejected = device_of(disk);
    return approve(context, |state| {
        // What: `strip_prefix` gives what follows the whole device's name, such as `s1`.
        // Why: `disk4` holds `disk4s1` but not `disk40`.
        return state
            .device
            .strip_prefix(&ejected)
            .is_some_and(|rest| return rest.is_empty() || rest.starts_with('s'));
    });
}

/// A disk appeared or its properties changed:
/// see whether the watched volume is mounted,
/// and where.
fn look_at(
    disk: system::Ref,
    context: *mut c_void,
) {
    let shared = unsafe { &*(context as *const Shared) };
    let device = device_of(disk);
    let (mount_point, uuid) = described(disk);
    let mut state = locked(shared);
    let same_uuid = !uuid.is_null()
        && !state.uuid.is_null()
        && unsafe { system::CFEqual(uuid, state.uuid) } != 0;
    if !uuid.is_null() {
        unsafe { system::CFRelease(uuid) };
    }
    if state.device == device {
        state.watched.seen_at(mount_point);
    } else if same_uuid && state.watched.mounted_at().is_none() && mount_point.is_some() {
        // The same volume under a new device name.
        state.device = device;
        state.watched.seen_at(mount_point);
    }
}

/// A disk appeared.
extern "C" fn appeared(
    disk: system::Ref,
    context: *mut c_void,
) {
    look_at(disk, context);
}

/// A disk's properties changed.
extern "C" fn changed(
    disk: system::Ref,
    _keys: system::Ref,
    context: *mut c_void,
) {
    look_at(disk, context);
}

/// A disk is gone.
extern "C" fn disappeared(
    disk: system::Ref,
    context: *mut c_void,
) {
    let shared = unsafe { &*(context as *const Shared) };
    let device = device_of(disk);
    let mut state = locked(shared);
    if state.device == device {
        state.watched.seen_at(None);
    }
}

/// Nothing to do;
/// running it on the queue means every earlier call back has ended.
extern "C" fn no_work(_context: *mut c_void) {}

/// The link to the arbitration service.
/// Dropping it ends the watch.
pub(crate) struct Session {
    /// The arbitration session.
    session: system::Ref,
    /// The queue the call backs run on.
    queue: system::Ref,
    /// What the call backs are given;
    /// an `Arc` is shared with the timer thread.
    shared: Arc<Shared>,
}

/// What:
///     `unsafe impl Send` promises that the value may move to another thread.
/// Why:
///     The raw pointers hide that from the compiler;
///     the system's objects may be released from any thread.
unsafe impl Send for Session {}

/// Stop the call backs,
/// wait for a running one,
/// then release.
impl Drop for Session {
    /// A call back waiting for an answer is waited for,
    /// at most until its deadline.
    fn drop(&mut self) {
        unsafe {
            system::DASessionSetDispatchQueue(self.session, std::ptr::null());
            system::dispatch_sync_f(self.queue, std::ptr::null_mut(), no_work);
            system::CFRelease(self.session);
            system::dispatch_release(self.queue);
        }
        let state = locked(&self.shared);
        if !state.uuid.is_null() {
            unsafe { system::CFRelease(state.uuid) };
        }
    }
}

/// The mount point and device name of the volume that holds `path`,
/// from one `statfs` call.
fn volume_of(path: &Path) -> Result<(PathBuf, String), String> {
    let text = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| return String::from("the path holds a zero byte"))?;
    // What: `zeroed` makes the C record with every byte zero; `&mut` lends it to be filled in.
    // Why: `statfs` writes the answer there.
    let mut answer: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(text.as_ptr(), &mut answer) } != 0 {
        return Err(format!(
            "cannot look up {}: {}",
            path.display(),
            std::io::Error::last_os_error()
        ));
    }
    let on = unsafe { CStr::from_ptr(answer.f_mntonname.as_ptr()) };
    let from = unsafe { CStr::from_ptr(answer.f_mntfromname.as_ptr()) }.to_string_lossy();
    let Some(device) = from.strip_prefix("/dev/") else {
        return Err(format!(
            "{} is not on a local disk ({from})",
            path.display()
        ));
    };
    let mount_point = PathBuf::from(std::ffi::OsStr::from_bytes(on.to_bytes()));
    return Ok((mount_point, device.to_string()));
}

/// Start watching the volume that holds `path`.
pub(crate) fn start(
    path: &Path,
    deadline: Duration,
    notices: Sender<Notice>,
) -> Result<Session, String> {
    let (mount_point, device) = volume_of(path)?;
    let name = CString::new(device.clone()).map_err(|_| return String::from("odd device name"))?;
    let session = unsafe { system::DASessionCreate(std::ptr::null()) };
    if session.is_null() {
        return Err(String::from(
            "the disk arbitration service cannot be reached",
        ));
    }
    let uuid = unsafe {
        let disk = system::DADiskCreateFromBSDName(std::ptr::null(), session, name.as_ptr());
        if disk.is_null() {
            system::CFRelease(session);
            return Err(format!(
                "the disk arbitration service does not know {device}"
            ));
        }
        let (_, uuid) = described(disk);
        system::CFRelease(disk);
        uuid
    };
    let (wake, woken) = mpsc::channel();
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            watched: Watched::new(notices, deadline, mount_point),
            device,
            uuid,
        }),
        wake,
    });
    // What: `Weak` is a reference that does not keep the value alive.
    // Why: when the session is dropped the record goes, the sender with it, and this thread ends.
    let weak = Arc::downgrade(&shared);
    std::thread::spawn(move || {
        loop {
            let pending = match weak.upgrade() {
                Some(alive) => locked(&alive).watched.wait_for(Instant::now()),
                None => return,
            };
            let woke = match pending {
                Some(wait) => woken.recv_timeout(wait),
                None => woken
                    .recv()
                    .map_err(|_| return RecvTimeoutError::Disconnected),
            };
            if woke == Err(RecvTimeoutError::Disconnected) {
                return;
            }
            if let Some(alive) = weak.upgrade() {
                locked(&alive).watched.time_passed(Instant::now());
            }
        }
    });
    let context = Arc::as_ptr(&shared) as *mut c_void;
    let queue = unsafe {
        let queue =
            system::dispatch_queue_create(c"drive-unmount-notice".as_ptr(), std::ptr::null());
        let any: system::Ref = std::ptr::null();
        system::DARegisterDiskUnmountApprovalCallback(session, any, before_unmount, context);
        system::DARegisterDiskEjectApprovalCallback(session, any, before_eject, context);
        system::DARegisterDiskAppearedCallback(session, any, appeared, context);
        system::DARegisterDiskDisappearedCallback(session, any, disappeared, context);
        system::DARegisterDiskDescriptionChangedCallback(session, any, any, changed, context);
        system::DASessionSetDispatchQueue(session, queue);
        queue
    };
    return Ok(Session {
        session,
        queue,
        shared,
    });
}

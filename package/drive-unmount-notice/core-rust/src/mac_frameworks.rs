//! The few functions of DiskArbitration,
//! CoreFoundation and libdispatch this crate calls,
//! declared by hand so that no binding crate is added.
//! Each signature is as Apple's headers give it:
//! `DADisk.h`,
//! `DASession.h`,
//! `DiskArbitration.h`,
//! `CFDictionary.h`,
//! `CFURL.h` and `dispatch/queue.h`.

/// Import the C types of a pointer to anything and of one character.
/// What:
///     `c_void` is C's "no particular type",
/// `c_char` C's character.
/// Why:
///     The system's objects are handled only through pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pointer = unknown;
/// ```
use std::ffi::{
    c_char,
    c_void,
};

/// What:
///     `*const c_void` is a raw address the compiler does not check,
///     never written through here.
///     `type` gives it a name.
/// Why:
///     Every CoreFoundation and DiskArbitration object is such an address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ref = unknown;
/// ```
pub(crate) type Ref = *const c_void;

/// What:
///     `extern "C" fn(..)` is the type of a function the system can call back.
///     The first argument is the disk,
///     the second the pointer given at registration.
///     The return value is a refusal object,
///     or null to agree.
/// Why:
///     Unmount and eject approvals are asked this way.
pub(crate) type Approval = extern "C" fn(Ref, *mut c_void) -> Ref;
/// A call back with nothing to answer:
/// a disk appeared or disappeared.
pub(crate) type Told = extern "C" fn(Ref, *mut c_void);
/// A call back for changed properties of a disk.
pub(crate) type Changed = extern "C" fn(Ref, Ref, *mut c_void);

// What: `#[link]` names the system library the declared functions live in; `unsafe extern "C"` says the
// compiler cannot check these declarations.
// Why: there is no Rust code behind them.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Give up a reference to an object.
    pub(crate) fn CFRelease(object: Ref);
    /// Take one more reference to an object.
    pub(crate) fn CFRetain(object: Ref) -> Ref;
    /// Whether two objects hold the same value;
    /// `u8` is C's one-byte boolean.
    pub(crate) fn CFEqual(
        one: Ref,
        other: Ref,
    ) -> u8;
    /// The value under a key of a dictionary,
    /// or null.
    pub(crate) fn CFDictionaryGetValue(
        dictionary: Ref,
        key: Ref,
    ) -> Ref;
    /// Write a file URL's path into `buffer`;
    /// `isize` is C's signed length.
    pub(crate) fn CFURLGetFileSystemRepresentation(
        url: Ref,
        resolve: u8,
        buffer: *mut u8,
        length: isize,
    ) -> u8;
}

#[link(name = "DiskArbitration", kind = "framework")]
unsafe extern "C" {
    /// Key of a disk's mount point in its description.
    pub(crate) static kDADiskDescriptionVolumePathKey: Ref;
    /// Key of a volume's UUID in its description.
    pub(crate) static kDADiskDescriptionVolumeUUIDKey: Ref;
    /// Open a link to the disk arbitration service.
    pub(crate) fn DASessionCreate(allocator: Ref) -> Ref;
    /// Choose the queue call backs run on;
    /// null stops them.
    pub(crate) fn DASessionSetDispatchQueue(
        session: Ref,
        queue: Ref,
    );
    /// The disk object of a device name such as `disk4s1`.
    pub(crate) fn DADiskCreateFromBSDName(
        allocator: Ref,
        session: Ref,
        name: *const c_char,
    ) -> Ref;
    /// The device name of a disk object,
    /// or null.
    pub(crate) fn DADiskGetBSDName(disk: Ref) -> *const c_char;
    /// The disk object of the whole device a volume is on.
    pub(crate) fn DADiskCopyWholeDisk(disk: Ref) -> Ref;
    /// The properties of a disk,
    /// or null when it is gone.
    pub(crate) fn DADiskCopyDescription(disk: Ref) -> Ref;
    /// Be asked before a volume is unmounted.
    pub(crate) fn DARegisterDiskUnmountApprovalCallback(
        session: Ref,
        matching: Ref,
        call: Approval,
        context: *mut c_void,
    );
    /// Be asked before a device is ejected.
    pub(crate) fn DARegisterDiskEjectApprovalCallback(
        session: Ref,
        matching: Ref,
        call: Approval,
        context: *mut c_void,
    );
    /// Be told of new disks.
    pub(crate) fn DARegisterDiskAppearedCallback(
        session: Ref,
        matching: Ref,
        call: Told,
        context: *mut c_void,
    );
    /// Be told of disks that are gone.
    pub(crate) fn DARegisterDiskDisappearedCallback(
        session: Ref,
        matching: Ref,
        call: Told,
        context: *mut c_void,
    );
    /// Be told of changed properties,
    /// such as a mount point.
    pub(crate) fn DARegisterDiskDescriptionChangedCallback(
        session: Ref,
        matching: Ref,
        watch: Ref,
        call: Changed,
        context: *mut c_void,
    );
}

// libdispatch is part of the system library every program links.
unsafe extern "C" {
    /// A new queue that runs one piece of work at a time.
    pub(crate) fn dispatch_queue_create(
        label: *const c_char,
        attributes: Ref,
    ) -> Ref;
    /// Run `work` on the queue and wait for it.
    pub(crate) fn dispatch_sync_f(
        queue: Ref,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
    /// Give up a reference to a queue.
    pub(crate) fn dispatch_release(queue: Ref);
}

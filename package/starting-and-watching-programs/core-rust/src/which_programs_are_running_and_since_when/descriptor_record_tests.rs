//! Controls for the one read of a descriptor's own record.

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// What:
///  The capability ABI version whose data holds 64 capabilities in two 32-bit words (`linux/capability.h`).
/// Why:
///  `capget(2)` and `capset(2)` reject another version,
///  and this one is the kernel's current 64-bit layout.
#[cfg(target_os = "linux")]
const LINUX_CAPABILITY_VERSION_3: u32 = 0x2008_0522;

/// What:
///  `CAP_DAC_OVERRIDE` in `linux/capability.h` (capability number 1):
///  bypass file read,
///  write and search permission checks.
/// Why:
///  It lets root read a mode-000 directory,
///  and this file clears it to let the kernel refuse a link for a root reader as it does for a plain account.
#[cfg(target_os = "linux")]
const CAP_DAC_OVERRIDE: u32 = 1;

/// What:
///  `CAP_DAC_READ_SEARCH` in `linux/capability.h` (capability number 2):
///  bypass directory search and read permission checks.
/// Why:
///  Root holds both it and `CAP_DAC_OVERRIDE`,
///  and either one alone lets a root reader search a mode-000 directory,
///  so both are cleared for the read under test.
#[cfg(target_os = "linux")]
const CAP_DAC_READ_SEARCH: u32 = 2;

/// What:
///  The header `capget(2)` and `capset(2)` take:
///  the capability ABI version and the thread number,
///  zero for the calling thread.
/// Why:
///  The kernel reads both fields and `pid = 0` changes the calling thread alone,
///  so another thread of a test binary is never touched.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
#[repr(C)]
struct CapabilityHeader {
    /// The capability ABI version the data words follow.
    version: u32,
    /// The thread whose capabilities are read or written,
    /// zero for the calling thread.
    pid: i32,
}

/// What:
///  One 32-bit word of a thread's effective,
///  permitted and inheritable capability sets.
/// Why:
///  `linux/capability.h` lays out three `u32` words per capability word,
///  and a 64-bit kernel takes an array of two of them.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
#[repr(C)]
struct CapabilityData {
    /// The capabilities this thread may use now.
    effective: u32,
    /// The capabilities this thread may add to its effective set.
    permitted: u32,
    /// The capabilities this thread hands to a program it executes.
    inheritable: u32,
}

/// What:
///  The capability words a thread had before this file cleared one effective bit,
///  put back when the guard drops.
/// Why:
///  A test that wants a root reader treated as a plain account clears `CAP_DAC_OVERRIDE` for one read,
///  and restoring the original words keeps a panic from leaving the test process with another capability set.
#[cfg(target_os = "linux")]
struct EffectiveCapabilityRestored {
    /// The header `capset(2)` reads its version and thread number from.
    header: CapabilityHeader,
    /// The original data words copied before one effective bit was cleared.
    data: [CapabilityData; 2],
}

/// How the guard puts the thread's capability sets back.
#[cfg(target_os = "linux")]
impl Drop for EffectiveCapabilityRestored {
    /// What:
    ///  `fn drop(&mut self)` writes the saved capability data words back through `capset(2)`.
    /// Why:
    ///  The read under test must not leave the test process without the capability it cleared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void { capset(this.header, this.data); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: `header` and `data` are valid for the call and the kernel copies them before returning.
        let answer: libc::c_long =
            unsafe { libc::syscall(libc::SYS_capset, &raw mut self.header, self.data.as_ptr()) };
        assert_eq!(
            answer,
            0,
            "the capability words this control saved are put back: {}",
            std::io::Error::last_os_error()
        );
    }
}

/// What:
///  Clears every capability in `capabilities` from the calling thread's effective capability set and answers a guard that restores the original sets.
/// Why:
///  A thread running as root holds both `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` and reads a mode-000 directory,
///  so a control of the kernel's permission refusal cannot plant that refusal for root without reading as an account that lacks both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearCapabilitiesEffectively(capabilities: readonly number[]): EffectiveCapabilityRestored {
///   const original = capget();
///   const cleared = clearEffectiveBits(original, capabilities);
///   capset(cleared);
///   return guardRestoring(original);
/// }
/// ```
#[cfg(target_os = "linux")]
fn clear_capabilities_effectively(capabilities: &[u32]) -> EffectiveCapabilityRestored {
    // What: the header naming the 64-capability layout and the calling thread.
    // Why:  `capget` fills its data words for that version and thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = { version: 0x20080522, pid: 0 };
    // ```
    let mut header: CapabilityHeader = CapabilityHeader {
        version: LINUX_CAPABILITY_VERSION_3,
        pid: 0,
    };
    // What: two zeroed 32-bit capability words, one for capabilities 0 to 31 and one for 32 to 63.
    // Why:  `capget(2)` writes the thread's effective, permitted and inheritable sets into this array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = [{ effective: 0, permitted: 0, inheritable: 0 }, { effective: 0, permitted: 0, inheritable: 0 }];
    // ```
    let mut data: [CapabilityData; 2] = [
        CapabilityData {
            effective: 0,
            permitted: 0,
            inheritable: 0,
        },
        CapabilityData {
            effective: 0,
            permitted: 0,
            inheritable: 0,
        },
    ];
    // SAFETY: `header` and `data` are valid for the call and the kernel copies both before returning.
    let got: libc::c_long =
        unsafe { libc::syscall(libc::SYS_capget, &raw mut header, data.as_mut_ptr()) };
    assert_eq!(
        got,
        0,
        "the kernel answers this thread's capabilities: {}",
        std::io::Error::last_os_error()
    );
    // What: the capability words as the kernel gave them, kept to restore after the read.
    // Why:  `data` is changed below, and the guard must write the original sets back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const original = structuredClone(data);
    // ```
    let original: [CapabilityData; 2] = data;
    // What: each named capability's bit cleared from its word of this thread's effective set.
    // Why:  capabilities above 31 live in the second word of the 64-capability layout,
    //  and both directory-search capabilities must be gone before the kernel refuses the link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const capability of capabilities) { const word = Math.floor(capability / 32); const bit = 1 << (capability % 32); data[word].effective &= ~bit; }
    // ```
    for &capability in capabilities {
        // What: the index of the 32-bit word and the bit inside it that name this capability.
        // Why:  capabilities above 31 live in the second word of the 64-capability layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = Math.floor(capability / 32); const bit = 1 << (capability % 32);
        // ```
        let word: usize = usize::try_from(capability / u32::BITS)
            .expect("a capability number names one of the two words");
        // What: the one bit of that word that stands for this capability.
        // Why:  each capability is one bit, and clearing it removes this capability alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bit = 1 << (capability % 32);
        // ```
        let bit: u32 = 1u32 << (capability % u32::BITS);
        data[word].effective &= !bit;
    }
    // SAFETY: `header` and `data` are valid for the call and the kernel copies both before returning.
    let set: libc::c_long =
        unsafe { libc::syscall(libc::SYS_capset, &raw mut header, data.as_ptr()) };
    assert_eq!(
        set,
        0,
        "the kernel clears the named capabilities from this thread's effective set: {}",
        std::io::Error::last_os_error()
    );
    // What: the guard holding the saved words and the header that restores them.
    // Why:  the guard drops after the read and writes the saved sets back even on a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { header, data: original };
    // ```
    return EffectiveCapabilityRestored {
        header,
        data: original,
    };
}

/// A process table directory whose descriptor `fd` is a link to `target` and whose record is `record`.
/// Why:
///  A control's `/proc` is a directory of links,
/// and the record of one descriptor is a file beside it.
fn table(
    root: &Path,
    fd: &str,
    target: &str,
    record: Option<&str>,
) -> PathBuf {
    let process: PathBuf = root.join("proc").join("4242");
    std::fs::create_dir_all(process.join("fd")).expect("the descriptor directory");
    std::fs::create_dir_all(process.join("fdinfo")).expect("the record directory");
    std::os::unix::fs::symlink(target, process.join("fd").join(fd))
        .expect("a descriptor of the control's own");
    if let Some(text) = record {
        std::fs::write(process.join("fdinfo").join(fd), text).expect("a record");
    }
    return process;
}

/// A descriptor whose link text is not a path is of no file of a file system,
/// and its record is not opened.
/// Why:
///  The record's own file is a directory here,
/// which no read can open:
/// a scan that opened it would report the refusal.
#[test]
fn a_descriptor_that_is_not_a_file_is_answered_without_opening_its_record() {
    let root: PathBuf = fixture("descriptor-record-anonymous");
    let process: PathBuf = table(root.as_path(), "3", "anon_inode:inotify", None);
    std::fs::create_dir_all(process.join("fdinfo").join("3")).expect("a record no read can open");
    assert_eq!(
        descriptor_record(
            process.as_path(),
            std::ffi::OsStr::new("3"),
            Targeted::RealFile
        ),
        Record::NotTheTarget
    );
    remove(root.as_path());
}

/// A pipe is a file a scan for an anonymous file looks for,
/// and it is read;
/// a kernel anonymous inode is not,
/// and it is not.
/// Why:
///  A step's own output pipe is found by its mount number and inode,
/// so skipping every text that is not a path would lose every holder of a pipe.
#[test]
fn an_anonymous_target_reads_a_pipe_and_skips_a_kernel_anonymous_inode() {
    let root: PathBuf = fixture("descriptor-record-pipe");
    let pipe: PathBuf = table(
        root.as_path(),
        "5",
        "pipe:[42]",
        Some("pos:\t0\nflags:\t00\nmnt_id:\t9\nino:\t42\n"),
    );
    assert_eq!(
        descriptor_record(
            pipe.as_path(),
            std::ffi::OsStr::new("5"),
            Targeted::AnonymousFile
        ),
        Record::Text(String::from("pos:\t0\nflags:\t00\nmnt_id:\t9\nino:\t42\n"))
    );
    let inotify: PathBuf = table(root.as_path(), "6", "anon_inode:inotify", None);
    std::fs::create_dir_all(inotify.join("fdinfo").join("6")).expect("a record no read can open");
    assert_eq!(
        descriptor_record(
            inotify.as_path(),
            std::ffi::OsStr::new("6"),
            Targeted::AnonymousFile
        ),
        Record::NotTheTarget
    );
    remove(root.as_path());
}

/// A record that fits is taken whole,
/// one of exactly the bound included.
#[test]
fn a_record_that_fits_the_bound_is_taken() {
    let root: PathBuf = fixture("descriptor-record-fits");
    let record: String = record_of_length(RECORD_BYTES_AT_MOST);
    let process: PathBuf = table(root.as_path(), "3", "/a/file", Some(record.as_str()));
    assert_eq!(
        descriptor_record(
            process.as_path(),
            std::ffi::OsStr::new("3"),
            Targeted::RealFile
        ),
        Record::Text(record),
        "a record of exactly the bound is a record that fits"
    );
    remove(root.as_path());
}

/// A record one byte past the bound is not used at all.
/// Why:
///  What a record holds is decided by the process that holds the descriptor,
/// and a scan that took it anyway would hold whatever that process decided.
#[test]
fn a_record_past_the_bound_is_not_used() {
    let root: PathBuf = fixture("descriptor-record-past");
    let record: String = record_of_length(RECORD_BYTES_AT_MOST + 1);
    let process: PathBuf = table(root.as_path(), "3", "/a/file", Some(record.as_str()));
    assert_eq!(
        descriptor_record(
            process.as_path(),
            std::ffi::OsStr::new("3"),
            Targeted::RealFile
        ),
        Record::BeyondBound
    );
    remove(root.as_path());
}

/// A record that cannot be opened is the kernel's own refusal,
/// and not a bound's.
#[test]
fn a_record_that_cannot_be_opened_is_reported() {
    let root: PathBuf = fixture("descriptor-record-unreadable");
    let process: PathBuf = table(root.as_path(), "3", "/a/file", None);
    match descriptor_record(
        process.as_path(),
        std::ffi::OsStr::new("3"),
        Targeted::RealFile,
    ) {
        Record::Unreadable {
            kind,
            reason,
        } => assert_eq!(kind, std::io::ErrorKind::NotFound, "{reason}"),
        other => panic!("a record that is not there is unreadable: {other:?}"),
    }
    remove(root.as_path());
}

/// A link whose text cannot be produced is a descriptor whose kind is unknown,
/// which a caller reads as a file that may be held.
/// Why:
///  `readlink(2)` of `/proc/<pid>/fd/<n>` answers `EINVAL` when the entry is no link and `EACCES` when the kernel refuses
/// the scan that entry,
///  and only the second of those is the "could not look at this process" case the callers tolerated before this gate.
#[test]
fn a_link_that_cannot_be_read_is_a_kind_unknown() {
    let root: PathBuf = fixture("descriptor-record-no-link");
    let process: PathBuf = table(root.as_path(), "3", "/a/file", None);
    std::fs::remove_file(process.join("fd").join("3")).expect("the link");
    std::fs::write(process.join("fd").join("3"), b"not a link").expect("an entry that is no link");
    match descriptor_record(
        process.as_path(),
        std::ffi::OsStr::new("3"),
        Targeted::RealFile,
    ) {
        Record::KindUnknown {
            kind,
            reason,
        } => assert_eq!(kind, std::io::ErrorKind::InvalidInput, "{reason}"),
        other => panic!("an entry that is no link has an unknown kind: {other:?}"),
    }
    remove(root.as_path());
}

/// A descriptor that closed during the walk is gone,
/// and the race is no evidence about the file.
#[test]
fn a_descriptor_that_closed_is_gone() {
    let root: PathBuf = fixture("descriptor-record-gone");
    let process: PathBuf = table(root.as_path(), "3", "/a/file", None);
    std::fs::remove_file(process.join("fd").join("3"))
        .expect("the descriptor's link, as the holder's own close takes it");
    assert_eq!(
        descriptor_record(
            process.as_path(),
            std::ffi::OsStr::new("3"),
            Targeted::RealFile
        ),
        Record::Gone
    );
    remove(root.as_path());
}

/// A descriptor the kernel refuses this scan is a process it could not look at,
/// which is the case the callers tolerated before the gate and not a file that may be held.
#[cfg(target_os = "linux")]
#[test]
fn a_link_the_kernel_refuses_is_a_record_unreadable() {
    use std::os::unix::fs::PermissionsExt as _;
    let root: PathBuf = fixture("descriptor-record-refused");
    let process: PathBuf = table(root.as_path(), "3", "/a/file", None);
    std::fs::set_permissions(process.join("fd"), std::fs::Permissions::from_mode(0o000))
        .expect("hide the descriptor directory");
    // What: the link the kernel is asked to read, which a mode-000 directory hides from a plain account.
    // Why:  probing the exact read tells whether this process is refused as a plain account is, or holds CAP_DAC_OVERRIDE.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = process.join('fd').join('3');
    // ```
    let link: PathBuf = process.join("fd").join("3");
    // What: the guard that puts `CAP_DAC_OVERRIDE` back where the probe shows this process holds it.
    // Why:  a root reader holds it and reads the mode-000 directory, so the control clears it for the read under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cleared: EffectiveCapabilityRestored | undefined;
    // if (readlinkSucceeded(link)) { cleared = clearCapabilityEffectively(CAP_DAC_OVERRIDE); }
    // ```
    let cleared: Option<EffectiveCapabilityRestored> = if std::fs::read_link(link.as_path()).is_ok()
    {
        // What: the guard clearing `CAP_DAC_OVERRIDE` from this thread's effective set for the read below.
        // Why:  the kernel refuses a mode-000 directory to a reader without that capability, as it does to a plain account.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = clearCapabilityEffectively(CAP_DAC_OVERRIDE);
        // ```
        let guard: EffectiveCapabilityRestored =
            clear_capabilities_effectively(&[CAP_DAC_OVERRIDE, CAP_DAC_READ_SEARCH]);
        match std::fs::read_link(link.as_path()) {
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => Some(guard),
            other => panic!(
                "without CAP_DAC_OVERRIDE and CAP_DAC_READ_SEARCH the kernel refuses the link in a mode-000 directory: {other:?}"
            ),
        }
    } else {
        None
    };
    let found: Record = descriptor_record(
        process.as_path(),
        std::ffi::OsStr::new("3"),
        Targeted::RealFile,
    );
    drop(cleared);
    std::fs::set_permissions(process.join("fd"), std::fs::Permissions::from_mode(0o700))
        .expect("reveal the descriptor directory");
    match found {
        Record::Unreadable {
            kind,
            reason,
        } => assert_eq!(kind, std::io::ErrorKind::PermissionDenied, "{reason}"),
        other => panic!(
            "a descriptor the kernel refuses is a record this scan could not read: {other:?}"
        ),
    }
    remove(root.as_path());
}

/// The number of the last `key:` line of a record is the one a scan takes.
/// Why:
///  A record holds one `ino:` and one `mnt_id:` line today,
/// and the parse of a record has always taken the last of a key it saw.
#[test]
fn the_last_line_of_a_key_names_the_number() {
    let first: u64 = 7;
    let second: u64 = 11;
    let text: String =
        format!("pos:\t0\nmnt_id:\t{first}\nino:\t{second}\nmnt_id:\t{second}\nino:\t{first}\n");
    assert_eq!(inode_in(text.as_str()), Some(first));
    assert_eq!(mount_id_in(text.as_str()), Some(second));
    assert_eq!(
        inode_in("pos:\t0\n"),
        None,
        "a record with no `ino:` line names no inode"
    );
}

/// A record of exactly `length` bytes that still holds an `ino:` line.
fn record_of_length(length: usize) -> String {
    let head: String = String::from("ino:\t1\n");
    let filler: String = String::from("x".repeat(length - head.len() - 1));
    let text: String = format!("{head}{filler}\n");
    assert_eq!(
        text.len(),
        length,
        "the control's own record is as long as it says"
    );
    return text;
}

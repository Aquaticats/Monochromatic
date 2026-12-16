//! What:
//! The identity that travels with a lean cleanup claim through rename and a later sweep.
//! Why:
//! On ext4 a new entry can receive a removed entry's inode number immediately.
//! Read both the numbers and a Linux file handle from one open entry so a rename cannot splice two readings.
//! Keep a digest of the handle type and bytes in the trash name.
//! A later process can compare that digest without storing a handle anyone could use to open the file.
//! Neither content nor change time identifies the entry.
//! Both can change while the claim still owns it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claimIdentityOf = (path: string) => withPathDescriptor(path, { follow: false }, fd => ({
//!   ...fileNumbers(fd), fingerprint: sha256(linuxFileHandle(fd)),
//! }));
//! ```

/// Imports opening an entry without following its final link or reading its contents.
use rustix::fs::{
    Mode,
    OFlags,
    open,
};
/// Imports a fixed length digest for the variable length handle.
use sha2::{
    Digest,
    Sha256,
    digest::Output,
};
/// Imports the descriptor and metadata of the same open entry and the errors a refusal carries.
use std::{
    fmt::Write,
    fs::File,
    io,
    os::{
        fd::AsRawFd,
        unix::fs::MetadataExt,
    },
    path::Path,
};

/// The device and inode support the file system boundary and its diagnostics.
/// The fingerprint distinguishes successive owners of the same numbers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClaimIdentity {
    /// File system containing the entry.
    pub device: u64,
    /// Inode number within that file system.
    pub inode: u64,
    /// A digest of the Linux handle type followed by the exact bytes the kernel returned.
    fingerprint: Output<Sha256>,
}

/// Storage for Linux's `struct file_handle` with its trailing flexible array.
/// The kernel header defines the capacity.
#[repr(C)]
struct HandleBuffer {
    /// Native layout including the input capacity and returned type and size.
    header: libc::file_handle,
    /// The trailing bytes the kernel fills.
    bytes: [u8; libc::MAX_HANDLE_SZ as usize],
}

/// What:
/// Read a handle for comparison from the descriptor pinned by the caller.
/// Why:
/// An unsupported or unreadable handle cannot authorize removal on inode numbers alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fingerprintOf = (file: FileHandle) => sha256(kindBytes(file), handleBytes(file));
/// ```
fn fingerprint_of(file: &File) -> io::Result<Output<Sha256>> {
    let mut buffer = HandleBuffer {
        header: libc::file_handle {
            handle_bytes: libc::MAX_HANDLE_SZ as u32,
            handle_type: 0,
            f_handle: [],
        },
        bytes: [0; libc::MAX_HANDLE_SZ as usize],
    };
    let mut mount_id = 0;
    // SAFETY: the C layout places the writable array directly after the header.
    // Its capacity equals handle_bytes and the pointer derives from the whole allocation.
    // The file, empty C string and writable mount id stay live throughout the call.
    let result = unsafe {
        libc::name_to_handle_at(
            file.as_raw_fd(),
            c"".as_ptr(),
            std::ptr::from_mut(&mut buffer).cast::<libc::file_handle>(),
            &mut mount_id,
            libc::AT_EMPTY_PATH | libc::AT_HANDLE_FID,
        )
    };
    if result != 0 {
        let error = io::Error::last_os_error();
        return Err(io::Error::new(
            error.kind(),
            format!(
                "name_to_handle_at could not identify this entry ({error}). Keep it until the file system can supply a stable file handle"
            ),
        ));
    }
    let length = buffer.header.handle_bytes as usize;
    if length == 0 || length > buffer.bytes.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("name_to_handle_at returned an unusable handle length of {length}"),
        ));
    }
    let mut digest = Sha256::new();
    digest.update(buffer.header.handle_type.to_le_bytes());
    digest.update(&buffer.bytes[..length]);
    return Ok(digest.finalize());
}

/// What:
/// Read one entry as it stands,
/// including a link itself or an unreadable directory.
/// Why:
/// A lookup of the path between the stat and the handle read could switch entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimIdentityOf = (path: string) => withPathDescriptor(path, { follow: false }, fd => ({
///   ...fileNumbers(fd), fingerprint: fingerprintOf(fd),
/// }));
/// ```
pub(super) fn claim_identity_of(path: &Path) -> io::Result<ClaimIdentity> {
    let file = File::from(open(
        path,
        OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    let metadata = file.metadata()?;
    return Ok(ClaimIdentity {
        device: metadata.dev(),
        inode: metadata.ino(),
        fingerprint: fingerprint_of(&file)?,
    });
}

/// The same encoding is read by a sweep after a restart.
impl ClaimIdentity {
    /// What:
    /// Write the digest as one filename field.
    /// Why:
    /// Fixed width hex leaves the field separator unambiguous.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fingerprintField = (identity: ClaimIdentity) => identity.fingerprint.toString('hex');
    /// ```
    pub(super) fn fingerprint_field(&self) -> String {
        let mut field = String::new();
        for byte in &self.fingerprint {
            write!(&mut field, "{byte:02x}").expect("writing to a string");
        }
        return field;
    }

    /// What:
    /// Recover a claim only when every byte of the digest is present as a pair of hex digits.
    /// Why:
    /// A truncated record or a previous format must leave the entry in place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const recorded = (device: bigint, inode: bigint, hex: string) => ({device, inode, fingerprint: parseDigest(hex)});
    /// ```
    pub(super) fn recorded(
        device: u64,
        inode: u64,
        hex: &str,
    ) -> Option<Self> {
        let mut fingerprint = Output::<Sha256>::default();
        let (pairs, remainder) = hex.as_bytes().as_chunks::<2>();
        if pairs.len() != fingerprint.len() || !remainder.is_empty() {
            return None;
        }
        for (slot, pair) in fingerprint.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
        }
        return Some(Self {
            device,
            inode,
            fingerprint,
        });
    }
}

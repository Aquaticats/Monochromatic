//! Asking macOS for the name a folder stores for one path part.
//! `getattrlist` with `ATTR_CMN_NAME` and `FSOPT_NOFOLLOW` reads the entry itself,
//! not the target of a symbolic link,
//! and returns the letters,
//! normalization and case the volume stores.

/// Import the NUL-terminated byte string and the owned operating-system string.
/// What:
///     `CString` owns bytes with a NUL after them,
///     which C calls take;
///     `OsString` owns an operating-system string,
///     which a path part can be.
/// Why:
///     `getattrlist` takes the path as a C string and the answer name is bytes that need not be UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CString = Uint8Array;
/// type OsString = string;
/// ```
use std::ffi::{
    CString,
    OsString,
};

/// Import the byte views of an operating-system string and the builder from bytes.
/// What:
///     `OsStrExt` lends a path's bytes as `&[u8]`
///     and `OsStringExt` builds an `OsString` from owned bytes.
/// Why:
///     A macOS name is arbitrary bytes and must survive without a UTF-8 conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer holds the raw bytes of a name.
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one,
///     the two path types of the standard library.
/// Why:
///     The function reads the named path and builds the answer part by part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// type PathBuf = string;
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// The size of the attribute buffer given to `getattrlist`.
/// A stored name is at most `NAME_MAX` bytes (255 on Apple volumes),
/// and the buffer also holds the total length and the attribute reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTRIBUTE_BUFFER_BYTES = 4096;
/// ```
const ATTRIBUTE_BUFFER_BYTES: usize = 4096;

/// Ask macOS for the name the folder stores for `path`'s last part.
/// `None` when the drive does not answer or the answer is not a usable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stored_name(path: string): string | undefined
/// ```
fn stored_name(path: &Path) -> Option<OsString> {
    // The path bytes become a C string so the C call can read them.
    let c_path: CString = CString::new(path.as_os_str().as_bytes()).ok()?;
    // The request says which attribute group is wanted and that it is the name.
    let mut request: libc::attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_NAME,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    // The answer area starts with a 32-bit length, then the attribute reference, then the name bytes.
    let mut answer: [u8; ATTRIBUTE_BUFFER_BYTES] = [0; ATTRIBUTE_BUFFER_BYTES];
    // `getattrlist` fills `answer`; `FSOPT_NOFOLLOW` keeps a symbolic link itself as the entry asked about.
    let answered: i32 = unsafe {
        libc::getattrlist(
            c_path.as_ptr(),
            std::ptr::from_mut(&mut request).cast(),
            answer.as_mut_ptr().cast(),
            ATTRIBUTE_BUFFER_BYTES,
            libc::FSOPT_NOFOLLOW,
        )
    };
    if answered != 0 {
        return None;
    }
    // The attribute reference follows the 32-bit length at bytes 4 to 12.
    let offset_bytes: [u8; 4] = answer[4..8].try_into().ok()?;
    let length_bytes: [u8; 4] = answer[8..12].try_into().ok()?;
    let data_offset: i64 = i64::from(i32::from_ne_bytes(offset_bytes));
    let attr_length: usize = usize::try_from(u32::from_ne_bytes(length_bytes)).ok()?;
    if attr_length == 0 {
        return None;
    }
    // `attr_dataoffset` counts from the start of the attribute reference, which is at byte 4.
    let start: usize = usize::try_from(4_i64.checked_add(data_offset)?).ok()?;
    let end: usize = start.checked_add(attr_length)?;
    if end > ATTRIBUTE_BUFFER_BYTES {
        return None;
    }
    // The name ends at its NUL byte when the system writes one before `attr_length`.
    let raw: &[u8] = &answer[start..end];
    let bytes: &[u8] = match raw.iter().position(|byte| *byte == 0) {
        Some(nul) => &raw[..nul],
        None => raw,
    };
    if bytes.is_empty() {
        return None;
    }
    // The answer bytes become an operating-system string again.
    return Some(OsString::from_vec(bytes.to_vec()));
}

/// Ask each part of `path` for its stored name and put the answers back into one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedNames(path: string): string {
///   let built = ""; let asked = "";
///   for (const part of parts(path)) { ... }
///   return built;
/// }
/// ```
pub(crate) fn stored_names(path: &Path) -> PathBuf {
    // The path built so far with stored names.
    let mut stored: PathBuf = PathBuf::new();
    // The same path with stored names, used to ask the next part.
    let mut asked: PathBuf = PathBuf::new();
    for part in path.components() {
        match part {
            // A root or drive prefix is copied as it is and is not an entry a folder can list.
            Component::Prefix(prefix) => {
                stored.push(prefix.as_os_str());
                asked.push(prefix.as_os_str());
            }
            Component::RootDir => {
                stored.push(Path::new("/"));
                asked.push(Path::new("/"));
            }
            // A `.` or `..` is kept and the drive resolves it while asking about the parts after it.
            Component::CurDir => {
                stored.push(".");
                asked.push(".");
            }
            Component::ParentDir => {
                stored.push("..");
                asked.push("..");
            }
            Component::Normal(name) => {
                asked.push(name);
                // A part the drive does not answer keeps the name it was given.
                let found: OsString = match stored_name(&asked) {
                    Some(stored_part) => stored_part,
                    None => name.to_os_string(),
                };
                stored.push(&found);
                // The next question uses the stored name so later parts see the same folder.
                asked.pop();
                asked.push(&found);
            }
        }
    }
    return stored;
}

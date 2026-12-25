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

/// Import the borrowed path type.
/// What:
///     `Path` borrows a path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The function reads the named path and does not take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// Import the question counter used by the tests.
/// What:
///     `AtomicUsize` is a number changed and read from any thread without a lock,
///     and `Ordering` names the memory order of an access.
/// Why:
///     Test threads count the `getattrlist` questions together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in on the main thread only; a test is single-threaded by default.
/// ```
#[cfg(test)]
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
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

/// How many `getattrlist` questions the tests have asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let questions = 0;
/// ```
#[cfg(test)]
static QUESTIONS: AtomicUsize = AtomicUsize::new(0);

/// How many parts the tests asked the system about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionsAsked(): number { return questions; }
/// ```
#[cfg(test)]
pub(crate) fn questions_asked() -> usize {
    return QUESTIONS.load(Ordering::Relaxed);
}

/// Forget the parts the tests asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetQuestions(): void { questions = 0; }
/// ```
#[cfg(test)]
pub(crate) fn forget_questions() {
    QUESTIONS.store(0, Ordering::Relaxed);
}

/// Find the first NUL byte of a name's raw bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeNul(raw: Uint8Array): Uint8Array {
///   const at = raw.indexOf(0);
///   return at < 0 ? raw : raw.slice(0, at);
/// }
/// ```
fn name_before_nul(raw: &[u8]) -> &[u8] {
    let mut index: usize = 0;
    while index < raw.len() {
        if raw[index] == 0 {
            return &raw[..index];
        }
        index += 1;
    }
    return raw;
}

/// Ask macOS for the name the folder stores for `path`'s last part.
/// `None` when the drive does not answer or the answer is not a usable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedPart(path: string): string | undefined
/// ```
pub(crate) fn stored_part(path: &Path) -> Option<OsString> {
    #[cfg(test)]
    QUESTIONS.fetch_add(1, Ordering::Relaxed);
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
    let bytes: &[u8] = name_before_nul(&answer[start..end]);
    if bytes.is_empty() {
        return None;
    }
    // The answer bytes become an operating-system string again.
    return Some(OsString::from_vec(bytes.to_vec()));
}

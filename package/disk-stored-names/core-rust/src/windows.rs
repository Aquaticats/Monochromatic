//! Asking Windows for the name a folder stores for one path part.
//! `FindFirstFileW` with the exact name answers with `WIN32_FIND_DATAW.cFileName`,
//! which is the name the folder stores,
//! without following a symbolic link.

/// Import the owned operating-system string.
/// What:
///     `OsString` holds one path part as Windows returned it.
/// Why:
///     A stored name is moved from the system answer into the built path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;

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

/// Import the wide-character views of an operating-system string.
/// What:
///     `OsStrExt` lends an `OsStr` as UTF-16 code units;
///     `OsStringExt` builds an `OsString` from owned UTF-16 code units.
/// Why:
///     Windows paths and `FindFirstFileW` are UTF-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS strings are UTF-16.
/// ```
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Import the question counter used by the tests.
/// What:
///     `AtomicUsize` is a number changed and read from any thread without a lock,
///     and `Ordering` names the memory order of an access.
/// Why:
///     Test threads count the `FindFirstFileW` questions together.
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

/// Import the find-file call,
/// its result record and its close call.
/// What:
///     `FindFirstFileW` answers with a handle and fills `WIN32_FIND_DATAW`;
///     `FindClose` releases the handle.
/// Why:
///     One question for an exact name gives the stored name without listing the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FindFirstFileW, FindClose } from 'win32';
/// ```
use windows_sys::Win32::Storage::FileSystem::{
    FindClose,
    FindFirstFileW,
    WIN32_FIND_DATAW,
};

/// Import the invalid handle value.
/// What:
///     `INVALID_HANDLE_VALUE` is what `FindFirstFileW` returns when the name is not there.
/// Why:
///     The call reports failure through the handle and not a status code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INVALID_HANDLE_VALUE = -1;
/// ```
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;

/// How many `FindFirstFileW` questions the tests have asked.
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

/// Read the name in a find-file record up to its NUL terminator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameOf(data: WIN32_FIND_DATAW): string {
///   const at = data.cFileName.indexOf(0);
///   return String.fromCharCode(...data.cFileName.slice(0, at < 0 ? undefined : at));
/// }
/// ```
fn name_of(data: &WIN32_FIND_DATAW) -> OsString {
    let mut length: usize = 0;
    while length < data.cFileName.len() && data.cFileName[length] != 0 {
        length += 1;
    }
    return OsString::from_wide(&data.cFileName[..length]);
}

/// Ask Windows for the name the folder stores for `path`'s last part.
/// `None` when the name holds a wildcard,
/// is not there or the drive does not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedPart(path: string): string | undefined
/// ```
pub(crate) fn stored_part(path: &Path) -> Option<OsString> {
    // A wildcard would make the call read the whole folder as a pattern.
    for character in path.as_os_str().encode_wide() {
        if character == u16::from(b'*') || character == u16::from(b'?') {
            return None;
        }
    }
    #[cfg(test)]
    QUESTIONS.fetch_add(1, Ordering::Relaxed);
    // The path becomes NUL-terminated UTF-16 for the C call.
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    // The record is zeroed before the call fills it.
    let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
    // The call answers a handle; failure is `INVALID_HANDLE_VALUE`.
    let handle = unsafe { FindFirstFileW(wide.as_ptr(), &mut data) };
    if handle == INVALID_HANDLE_VALUE {
        return None;
    }
    // The handle is closed whether or not the record is usable.
    unsafe {
        FindClose(handle);
    }
    let found: OsString = name_of(&data);
    if found.is_empty() {
        return None;
    }
    return Some(found);
}

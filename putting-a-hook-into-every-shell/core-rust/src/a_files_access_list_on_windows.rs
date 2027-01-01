//! What:
//! Copies the access list of one file onto another file on Windows.
//! Why:
//! A file that is replaced by a new one must keep who may read and write it,
//! and Windows names that list in a security descriptor instead of mode bits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: No JavaScript binding is shipped; this is the native Win32 security descriptor copy.
//! ```

/// What:
/// The standard library's part for errors.
/// Why:
/// A failed Windows call is returned as an `io::Error` with its code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

/// What:
/// The type for a borrowed path.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The old and the new file are only read as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The owned and borrowed wide strings that Windows calls take.
/// Why:
/// Every Windows path is UTF-16 behind a pointer to its first character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string is UTF-16 in the Win32 API.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
/// The error values,
/// the local memory handle and the call that frees a security descriptor.
/// Why:
/// `GetNamedSecurityInfoW` allocates a descriptor that has to be freed once,
/// and the two error values tell a missing file from a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error and memory helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};

/// What:
/// The calls that read and write a named file's access list,
/// the object type for a file,
/// and the descriptor that holds the list.
/// Why:
/// The security calls take a path and a pointer to the access list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named security calls.
/// ```
use windows::Win32::Security::Authorization::{
    GetNamedSecurityInfoW,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};

/// What:
/// The access list type and the two information flags:
/// one reads the access list and one protects it from changes by the parent folder.
/// Why:
/// Copying the list has to keep exactly who may use the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 DACL constants.
/// ```
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
};

/// What:
/// Gives `to` the access list that `from` has.
/// A `from` that is not there is no failure,
/// because the file replaces nothing and keeps what a new file gets.
/// Why:
/// A new file inherits the access list of its folder,
/// which differs from the one the replaced file had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheAccessListOf(from: string, to: string): void
/// ```
pub(crate) fn keep_the_access_list_of(
    from: &Path,
    to: &Path,
) -> io::Result<()> {
    // What:
    // `HSTRING` holds the path as the UTF-16 text Windows reads.
    // Why:
    // The security call takes its path as a pointer to UTF-16 characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromText = utf16(from);
    // ```
    let from_text: HSTRING = HSTRING::from(from.to_string_lossy().as_ref());
    // What:
    // `descriptor` receives the allocated security descriptor,
    // and `dacl` receives the pointer to the access list inside it.
    // Why:
    // Both are handed back by `GetNamedSecurityInfoW` and the descriptor is freed below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor = null; let dacl = null;
    // ```
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    // What:
    // `GetNamedSecurityInfoW` reads the access list of the file at the path.
    // Why:
    // The new file has to carry the same who-may-do-what entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = GetNamedSecurityInfoW(fromText, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, null, null, &dacl, null, &descriptor);
    // ```
    let read = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(from_text.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl),
            None,
            &mut descriptor,
        )
    };
    if read == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if read != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(read.0 as i32));
    }
    if dacl.is_null() {
        // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err(io::Error::other(format!(
            "{} has no access list to keep",
            from.display()
        )));
    }
    // What:
    // `HSTRING` holds the path of the new file as UTF-16 text.
    // Why:
    // The security call that applies the list takes the same kind of path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toText = utf16(to);
    // ```
    let to_text: HSTRING = HSTRING::from(to.to_string_lossy().as_ref());
    // What:
    // `SetNamedSecurityInfoW` gives the new file the read access list as its own protected list.
    // Why:
    // A protected list does not change when the folder's inherited entries differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const applied = SetNamedSecurityInfoW(toText, SE_FILE_OBJECT, DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION, null, null, dacl, null);
    // ```
    let applied = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(to_text.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if applied != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(applied.0 as i32));
    }
    return Ok(());
}

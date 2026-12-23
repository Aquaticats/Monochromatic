//! What:
//!     The pending folder and fresh data file names for raised changes.
//! Why:
//!     Each change gets its own file under the person's local application folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pendingFolder(): Result<string, string>
//! export function freshDataPath(folder: string): string
//! ```

/// What:
///     `std::fs::File` keeps the locked data file open until the raised part has read it.
/// Why:
///     A file opened with read-only sharing cannot be changed or deleted by another process.
use std::fs::File;
/// What:
///     `std::io::Write` writes the confirmed action text into the locked file.
/// Why:
///     The file is created first and written through the same handle that holds the lock.
use std::io::Write;
/// What:
///     `std::os::windows::io::FromRawHandle` wraps the Win32 file handle in a standard `File`.
/// Why:
///     Dropping the `File` closes the handle and releases the lock.
use std::os::windows::io::FromRawHandle;
/// What:
///     `std::sync::atomic::{ AtomicU64, Ordering }` makes a fresh number for each data file name.
/// Why:
///     Two pending changes at once never share one data file.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// What:
///     `std::time::{ SystemTime, UNIX_EPOCH }` gives another unique part of the data file name.
/// Why:
///     A file name combines the time with the process number and counter.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};
/// What:
///     `windows::Win32::Foundation::HANDLE` is the Win32 file handle type.
/// Why:
///     `CreateFileW` returns this handle and `File` takes ownership of it.
use windows::Win32::Foundation::{
    GENERIC_WRITE,
    HANDLE,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{CreateFileW, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, GENERIC_WRITE}`
///     create a new file that only this process may write or delete while it stays open.
/// Why:
///     Another program running as this person must not change the confirmed action during the permission window.
use windows::Win32::Storage::FileSystem::{
    CREATE_NEW,
    CreateFileW,
    FILE_ATTRIBUTE_NORMAL,
    FILE_SHARE_READ,
};
/// What:
///     `windows::core::{HSTRING, PCWSTR}` own and lend the wide path text.
/// Why:
///     `CreateFileW` takes a UTF-16 path.
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `FILE_COUNTER` numbers data files made in the same millisecond.
/// Why:
///     Two changes in one process never share one data file name.
static FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///     `pending_folder` returns `%LOCALAPPDATA%\wfwc\pending`.
/// Why:
///     The pending data files live where only this user can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pendingFolder(): string { return path.join(process.env.LOCALAPPDATA, 'wfwc', 'pending'); }
/// ```
pub(super) fn pending_folder() -> Result<std::path::PathBuf, String> {
    let base: Option<std::ffi::OsString> = std::env::var_os("LOCALAPPDATA");
    let Some(folder) = base else {
        return Err("cannot find your local application folder".to_string());
    };
    return Ok(std::path::PathBuf::from(folder)
        .join("wfwc")
        .join("pending"));
}

/// What:
///     `fresh_data_path` builds a new data file path inside the pending folder.
/// Why:
///     Each confirmed change gets its own data file and result file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshDataPath(folder: string): string { return path.join(folder, `change-${Date.now()}-${process.pid}-${counter++}.json`); }
/// ```
pub(super) fn fresh_data_path(folder: &std::path::Path) -> std::path::PathBuf {
    let millis: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| return duration.as_millis())
        .unwrap_or(0);
    let counter: u64 = FILE_COUNTER.fetch_add(1, Ordering::SeqCst);
    let process_id: u32 = std::process::id();
    let name: String = format!("change-{millis}-{process_id}-{counter}.json");
    return folder.join(name);
}

/// What:
///     `create_locked_file` makes a new file with read-only sharing and returns its open handle.
/// Why:
///     While the handle is open,
///     no other process can change or delete the confirmed action file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createLockedFile(path: string): File
/// ```
pub(super) fn create_locked_file(path: &std::path::Path) -> Result<File, String> {
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: The wide path lives through the call and the returned handle is owned below.
    let created: Result<HANDLE, _> = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_WRITE.0,
            FILE_SHARE_READ,
            None,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };
    // `match` wraps the returned handle in a `File` or reports the Windows error.
    let handle: HANDLE = match created {
        Ok(value) => value,
        Err(error) => {
            return Err(format!("cannot make the confirmed action file: {error}"));
        }
    };
    // SAFETY: The handle came from CreateFileW and is owned by the returned File.
    let file: File = unsafe { File::from_raw_handle(handle.0 as *mut _) };
    return Ok(file);
}

/// What:
///     `write_locked_text` replaces a locked file's contents with one text.
/// Why:
///     The console writes each confirmed action through the handle only it can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLockedText(file: File, text: string): Result<void, string>
/// ```
pub(super) fn write_locked_text(
    file: &mut File,
    text: &str,
) -> Result<(), String> {
    if let Err(error) = file.set_len(0) {
        return Err(format!("cannot write the confirmed action: {error}"));
    }
    if let Err(error) = file.write_all(text.as_bytes()) {
        return Err(format!("cannot write the confirmed action: {error}"));
    }
    if let Err(error) = file.flush() {
        return Err(format!("cannot write the confirmed action: {error}"));
    }
    return Ok(());
}

//! Windows:
//! the shell opens Explorer with the file selected,
//! and the folder alone where the shell refuses.

/// Imports the UTF-16 conversion of operating-system paths.
use std::os::windows::ffi::OsStrExt;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports the duration the shell message pump runs after the selection call.
use std::time::{
    Duration,
    Instant,
};

/// Imports the shell result handle.
use windows::Win32::Foundation::HINSTANCE;
/// Imports the COM apartment calls.
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE,
    CoInitializeEx,
    CoUninitialize,
};
/// Imports the item identifier list type.
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
/// Imports the shell calls that create the path's identifier,
/// split its folder,
/// ask Explorer to show it selected,
/// free the identifier,
/// and open the folder alone.
use windows::Win32::UI::Shell::{
    ILClone,
    ILCreateFromPathW,
    ILFindLastID,
    ILFree,
    ILRemoveLastID,
    SHOpenFolderAndSelectItems,
    ShellExecuteW,
};
/// Imports the message loop calls that let the shell finish the selection,
/// and the window-show command that ShellExecuteW takes.
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW,
    MSG,
    PM_REMOVE,
    PeekMessageW,
    SW_SHOWNORMAL,
    TranslateMessage,
};
/// Imports the HRESULT result type,
/// the Win32 boolean and wide string pointer.
use windows::core::{
    BOOL,
    Error,
    HRESULT,
    PCWSTR,
    w,
};

/// Imports the outcome and failure types.
use crate::{
    Answer,
    ShowError,
    Shown,
};

/// Tests of Windows selection and fallback.
#[cfg(test)]
#[path = "windows_tests.rs"]
mod tests;

/// What:
///     `ComApartment` keeps COM initialized on the calling thread for its lifetime.
/// Why:
///     `SHOpenFolderAndSelectItems` needs COM on the thread that calls it,
///     so the worker thread enters an apartment before the call and leaves it afterwards.
pub(crate) struct ComApartment {
    /// Whether this thread entered COM and must leave it when dropped.
    initialized: bool,
}

/// The methods of `ComApartment`.
impl ComApartment {
    /// What:
    ///     `enter` initializes COM as a single-threaded apartment on this thread.
    /// Why:
    ///     the shell's selection call runs on the crate's worker thread,
    ///     and an STA matches the shell's own apartment.
    ///
    /// # Errors
    /// Returns the Windows error text when `CoInitializeEx` fails.
    pub(crate) fn enter() -> Result<Self, String> {
        // SAFETY: CoInitializeEx takes no pointers and initializes the calling thread.
        let result: HRESULT =
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        if result.is_err() {
            return Err(format!("CoInitializeEx: {}", Error::from_hresult(result)));
        }
        return Ok(Self {
            initialized: true,
        });
    }
}

/// Leaves the COM apartment this thread entered.
impl Drop for ComApartment {
    /// What:
    ///     `drop` calls `CoUninitialize` once for the successful initialization.
    /// Why:
    ///     every successful `CoInitializeEx` needs its matching `CoUninitialize`.
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: `enter` initialized COM on this thread and the value stays on it.
            unsafe { CoUninitialize() };
        }
    }
}

/// What:
///     `OwnedPidl` owns a shell item identifier list allocated by the shell.
/// Why:
///     the parsed folder and file identifiers must be freed with `CoTaskMemFree`.
struct OwnedPidl {
    /// The allocation returned by `SHParseDisplayName`.
    pointer: *mut ITEMIDLIST,
}

/// The methods of `OwnedPidl`.
impl OwnedPidl {
    /// What:
    ///     `pointer` lends the identifier to the shell calls.
    /// Why:
    ///     the shell takes a pointer while this value keeps the allocation alive.
    fn pointer(&self) -> *const ITEMIDLIST {
        return self.pointer.cast_const();
    }
}

/// Frees the shell allocation when the identifier is dropped.
impl Drop for OwnedPidl {
    /// What:
    ///     `drop` frees the item identifier list with `ILFree`.
    /// Why:
    ///     the shell allocates the list and `ILFree` frees it.
    fn drop(&mut self) {
        // SAFETY: the pointer came from ILCreateFromPathW or ILClone and is freed once.
        unsafe { ILFree(Some(self.pointer())) };
    }
}

/// How long the worker's COM apartment pumps messages after a successful selection call.
/// Why:
///     `SHOpenFolderAndSelectItems` returns before Explorer has applied the selection;
///     measured on GitHub `windows-2025` in run 52052471308,
///     two seconds without a message pump left no selection and three seconds with one did.
const SELECTION_PUMP: Duration = Duration::from_secs(3);

/// What:
///     `pump_messages_for` dispatches the calling thread's Windows messages for `span`.
/// Why:
///     the shell finishes the selection through this thread's apartment messages,
///     so the worker thread must dispatch them before it leaves COM.
fn pump_messages_for(span: Duration) {
    let until: Instant = Instant::now() + span;
    let mut message: MSG = MSG::default();
    while Instant::now() < until {
        // SAFETY: `message` is a valid writable buffer for this thread's queue.
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.0 != 0 {
            // SAFETY: `message` was filled by PeekMessageW above.
            unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What:
///     `wide_path` encodes a path as a null-terminated UTF-16 buffer.
/// Why:
///     the shell's wide calls read UTF-16 text up to a terminating zero.
fn wide_path(path: &Path) -> Vec<u16> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    return wide;
}

/// What:
///     `show` opens Explorer with `path` selected through the shell,
///     and opens its folder alone where the shell refuses.
/// Why:
///     the public call runs this on its worker thread,
///     so COM initializes there without holding the window.
pub(crate) fn show(
    path: &Path,
    _activation_token: Option<&str>,
) -> Answer {
    let Some(parent): Option<&Path> = path.parent() else {
        return Err(ShowError::NoFolder(path.to_path_buf()));
    };
    let apartment: ComApartment = match ComApartment::enter() {
        Ok(apartment) => apartment,
        Err(reason) => {
            tracing::debug!(%reason, "COM did not start for the file selection");
            return open_folder(parent);
        }
    };
    let selected: Result<(), String> = select_item(path);
    if selected.is_ok() {
        pump_messages_for(SELECTION_PUMP);
    }
    drop(apartment);
    return match selected {
        Ok(()) => Ok(Shown::Selected),
        Err(reason) => {
            tracing::debug!(%reason, "the shell did not select the file");
            open_folder(parent)
        }
    };
}

/// What:
///     `select_item` asks the shell to open `path`'s folder with `path` selected.
/// Why:
///     `SHOpenFolderAndSelectItems` takes the folder's PIDL and the item PIDL,
///     so the folder and the file each parse through the shell.
///
/// # Errors
/// Returns the shell call's own error text when parsing or selecting fails.
fn select_item(path: &Path) -> Result<(), String> {
    let wide: Vec<u16> = wide_path(path);
    // SAFETY: `wide` is null-terminated and the call returns an allocated PIDL.
    let full_pointer: *mut ITEMIDLIST = unsafe { ILCreateFromPathW(PCWSTR(wide.as_ptr())) };
    if full_pointer.is_null() {
        return Err("ILCreateFromPathW returned null".to_string());
    }
    let full: OwnedPidl = OwnedPidl {
        pointer: full_pointer,
    };
    // SAFETY: `full` is a valid PIDL and the returned child pointer borrows its last identifier.
    let child_pointer: *const ITEMIDLIST = unsafe { ILFindLastID(full.pointer()) };
    // SAFETY: `full` is a valid PIDL and the call returns an allocated clone.
    let folder_pointer: *mut ITEMIDLIST = unsafe { ILClone(full.pointer()) };
    if folder_pointer.is_null() {
        return Err("ILClone returned null".to_string());
    }
    let folder: OwnedPidl = OwnedPidl {
        pointer: folder_pointer,
    };
    // SAFETY: `folder` is a cloned PIDL whose last identifier is removed here.
    let removed: BOOL = unsafe { ILRemoveLastID(Some(folder.pointer)) };
    if removed.0 == 0 {
        return Err("ILRemoveLastID found no folder".to_string());
    }
    let children: [*const ITEMIDLIST; 1] = [child_pointer];
    // SAFETY: both PIDLs are live and `children` holds the one child PIDL to select.
    return match unsafe { SHOpenFolderAndSelectItems(folder.pointer(), Some(&children), 0) } {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("SHOpenFolderAndSelectItems: {error}")),
    };
}

/// What:
///     `open_folder` asks the shell to open a folder in File Explorer.
/// Why:
///     where the shell refuses the selection call,
///     the folder alone still opens and the answer reports that only it opened.
///
/// # Errors
/// Returns `CouldNotStart` with the `ShellExecuteW` result when the folder does not open.
fn open_folder(folder: &Path) -> Answer {
    let wide: Vec<u16> = wide_path(folder);
    // SAFETY: `wide` is null-terminated and the operation string is a static wide literal.
    let result: HINSTANCE = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None::<&PCWSTR>,
            None::<&PCWSTR>,
            SW_SHOWNORMAL,
        )
    };
    let code: isize = result.0 as isize;
    if code > 32 {
        return Ok(Shown::FolderOpened);
    }
    return Err(ShowError::CouldNotStart(format!(
        "ShellExecuteW on {} returned {code}",
        folder.display()
    )));
}

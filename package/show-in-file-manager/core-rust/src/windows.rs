//! Windows:
//! the shell opens Explorer with the file selected,
//! and the folder alone where the shell refuses.

/// Imports the UTF-16 conversion of operating-system paths.
use std::os::windows::ffi::OsStrExt;
/// Imports the borrowed path type.
use std::path::Path;

/// Imports the Win32 boolean.
use windows::Win32::Foundation::BOOL;
/// Imports the shell result handle.
use windows::Win32::Foundation::HINSTANCE;
/// Imports the COM apartment calls and the PIDL memory freeing call.
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE,
    CoInitializeEx,
    CoTaskMemFree,
    CoUninitialize,
    IBindCtx,
};
/// Imports the item identifier list type.
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
/// Imports the shell calls that parse the path,
/// take the item's child identifier,
/// ask Explorer to show it selected,
/// and open the folder alone.
use windows::Win32::UI::Shell::{
    ILClone,
    ILFindLastID,
    ILRemoveLastID,
    SHOpenFolderAndSelectItems,
    SHParseDisplayName,
    ShellExecuteW,
};
/// Imports the window-show command that ShellExecuteW takes.
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
/// Imports the HRESULT result type and wide string pointer.
use windows::core::{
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
///     the parsed file identifier and its cloned folder identifier must be freed with `CoTaskMemFree`.
struct OwnedPidl {
    /// The allocation returned by `SHParseDisplayName` or `ILClone`.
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
    ///     `drop` frees the item identifier list with `CoTaskMemFree`.
    /// Why:
    ///     the shell allocates the list from the task memory allocator.
    fn drop(&mut self) {
        // SAFETY: the pointer came from SHParseDisplayName or ILClone and is freed once.
        unsafe { CoTaskMemFree(Some(self.pointer.cast::<std::ffi::c_void>().cast_const())) };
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
///     `SHOpenFolderAndSelectItems` takes the folder's PIDL and the child item's PIDL,
///     so the path is parsed once and its last identifier split from its folder.
///
/// # Errors
/// Returns the shell call's own error text when parsing or selecting fails.
fn select_item(path: &Path) -> Result<(), String> {
    let wide: Vec<u16> = wide_path(path);
    let mut item_pointer: *mut ITEMIDLIST = std::ptr::null_mut();
    // SAFETY: `wide` is null-terminated and `item_pointer` is writable.
    let parsed: windows::core::Result<()> = unsafe {
        SHParseDisplayName(
            PCWSTR(wide.as_ptr()),
            None::<&IBindCtx>,
            &mut item_pointer,
            0,
            None,
        )
    };
    if let Err(error) = parsed {
        return Err(format!("SHParseDisplayName: {error}"));
    }
    if item_pointer.is_null() {
        return Err("SHParseDisplayName returned no item".to_string());
    }
    let item: OwnedPidl = OwnedPidl {
        pointer: item_pointer,
    };
    // SAFETY: `item` is a valid PIDL for the lifetime of this function.
    let folder_pointer: *mut ITEMIDLIST = unsafe { ILClone(item.pointer()) };
    if folder_pointer.is_null() {
        return Err("ILClone returned no folder".to_string());
    }
    let folder: OwnedPidl = OwnedPidl {
        pointer: folder_pointer,
    };
    // SAFETY: `folder` is a cloned PIDL whose last identifier is removed here.
    let removed: BOOL = unsafe { ILRemoveLastID(Some(folder.pointer)) };
    if removed.0 == 0 {
        return Err("ILRemoveLastID found no folder".to_string());
    }
    // SAFETY: `item` remains alive and the returned child pointer borrows its last identifier.
    let child_pointer: *const ITEMIDLIST = unsafe { ILFindLastID(item.pointer()) }.cast_const();
    let children: [*const ITEMIDLIST; 1] = [child_pointer];
    // SAFETY: both PIDLs are live and `children` holds the one child identifier to select.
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

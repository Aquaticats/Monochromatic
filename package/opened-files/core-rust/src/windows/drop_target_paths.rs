//! Reads the paths Explorer put in a drop data object,
//! in Explorer's order and as exact UTF-16 units.

/// Imports the owned operating-system string.
/// What:
///     `OsString` is an owned operating-system string,
///     the sibling of the borrowed `OsStr` and of `String`.
/// Why:
///     `OsString::from_wide` rebuilds a path from raw UTF-16 units without replacing lone surrogates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;
/// Imports the UTF-16 builder extension on Windows.
/// What:
///     `OsStringExt::from_wide` builds an operating-system string from raw `u16` units.
/// Why:
///     Explorer's drop object uses UTF-16 and may hold code units that are not a Unicode scalar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node: String.fromCharCode(...units).
/// ```
use std::os::windows::ffi::OsStringExt;
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The extracted paths are handed on as the crate's owned path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Imports the clipboard format and the medium type of a COM data object.
/// What:
///     `IDataObject` is COM's container for clipboard or drop data;
///     `FORMATETC` names the wanted format and representation;
///     `STGMEDIUM` owns the transferred bytes once fetched;
///     `DVASPECT_CONTENT` asks for the content aspect;
///     `TYMED_HGLOBAL` asks for one global-memory block.
/// Why:
///     Explorer's drop target receives an `IDataObject` and asks it for `CF_HDROP`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native COM interfaces and structs.
/// ```
use windows::Win32::System::Com::{
    DVASPECT_CONTENT,
    FORMATETC,
    IDataObject,
    STGMEDIUM,
    TYMED_HGLOBAL,
};
/// Imports the drop format and the medium release call.
/// What:
///     `CF_HDROP` is the clipboard format holding a `DROPFILES` block with file paths;
///     `ReleaseStgMedium` frees the medium after the paths were copied out.
/// Why:
///     The paths are copied into Rust values first,
/// then the shell-owned block is released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native clipboard format and medium release helper.
/// ```
use windows::Win32::System::Ole::{
    CF_HDROP,
    ReleaseStgMedium,
};
/// Imports the shell call that reads paths from an `HDROP` handle.
/// What:
///     `DragQueryFileW` counts or copies the UTF-16 paths inside one `HDROP`;
///     `HDROP` is the opaque handle the `DROPFILES` block arrives in.
/// Why:
///     It copies each path into a buffer we size,
/// so paths over 260 characters still arrive whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native shell call for reading a DROPFILES block.
/// ```
use windows::Win32::UI::Shell::{
    DragQueryFileW,
    HDROP,
};

/// What:
///     `paths_from_data_object` asks `data` for its `CF_HDROP` list,
///     copies every path out in Explorer's order and releases the medium.
///     `&IDataObject` is a borrowed COM interface reference.
/// Why:
///     Dropping selected files on the registered verb hands the program one data object;
///     this function turns that object into the paths the existing delivery takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsFromDataObject(data: IDataObject): string[] { ... }
/// ```
pub(crate) fn paths_from_data_object(data: &IDataObject) -> Result<Vec<PathBuf>, String> {
    // What:     `format` names CF_HDROP, content aspect, no index and global memory.
    // Why:      Explorer stores the selected paths in this format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = { cfFormat: CF_HDROP, ptd: null, dwAspect: DVASPECT_CONTENT, lindex: -1, tymed: TYMED_HGLOBAL };
    // ```
    let format: FORMATETC = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: u32::try_from(TYMED_HGLOBAL.0).unwrap_or(0),
    };
    // What:     `medium` is the fetched global-memory block holding the paths.
    // Why:      `GetData` transfers ownership of one medium to this caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const medium = data.getData(format);
    // ```
    // SAFETY: `format` is a valid description and the returned medium is released below.
    let mut medium: STGMEDIUM = match unsafe { data.GetData(&format) } {
        Ok(found) => found,
        Err(error) => {
            // What:     Returns the Windows reason no CF_HDROP could be read.
            // Why:      A drop without the expected format cannot open any path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the drop data object has no file list: ${error.message}`);
            // ```
            return Err(format!("the drop data object has no file list: {error}"));
        }
    };
    // What:     `global` is the HGLOBAL handle inside the fetched medium.
    // Why:      `HDROP` and `HGLOBAL` both hold the same pointer value for CF_HDROP.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const global = medium.u.hGlobal;
    // ```
    // SAFETY: the medium's active union member is hGlobal for TYMED_HGLOBAL.
    let global = unsafe { medium.u.hGlobal };
    // What:     `hdrop` views that global handle as the shell's HDROP type.
    // Why:      `DragQueryFileW` takes an HDROP handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hdrop = new HDrop(global);
    // ```
    let hdrop: HDROP = HDROP(global.0);
    // What:     `result` is the copied path list or the decoding reason.
    // Why:      The medium must be released after copying and before returning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = pathsFromHdrop(hdrop);
    // ```
    let result: Result<Vec<PathBuf>, String> = paths_from_hdrop(hdrop);
    // What:     Releases the shell's global-memory block once.
    // Why:      The paths were copied, so the medium's memory is no longer needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // releaseStgMedium(medium);
    // ```
    // SAFETY: `medium` came from GetData and is released exactly once.
    unsafe {
        ReleaseStgMedium(&mut medium);
    }
    // What:     Returns the copied paths or the failure reason.
    // Why:      The caller receives Explorer's order and exact UTF-16 units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///     `paths_from_hdrop` copies every path in `hdrop` into owned `PathBuf` values.
///     `HDROP` is the shell handle to the `DROPFILES` block.
/// Why:
///     The paths must keep Explorer's order and exact UTF-16 units,
///     including long paths and lone surrogates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsFromHdrop(hdrop: HDrop): string[] { ... }
/// ```
fn paths_from_hdrop(hdrop: HDROP) -> Result<Vec<PathBuf>, String> {
    // What:     `count` is how many paths the block holds.
    // Why:      The loop asks for exactly that many indices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = dragQueryFileW(hdrop, 0xffffffff, null);
    // ```
    // SAFETY: `hdrop` is valid for this call.
    let count: u32 = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
    // What:     `paths` is the growable result list in Explorer's index order.
    // Why:      Each `DragQueryFileW` index is one selected item, folders included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<PathBuf> = Vec::with_capacity(usize::try_from(count).unwrap_or(0));
    // What:     `for index in 0..count` visits each path in the order the block stores it.
    // Why:      Reading indices in order preserves Explorer's selection order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < count; index += 1) { ... }
    // ```
    for index in 0..count {
        // What:     `length` is the path's count of UTF-16 units without its terminator.
        // Why:      The buffer below is sized exactly, so no MAX_PATH truncation happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = dragQueryFileW(hdrop, index, null);
        // ```
        // SAFETY: `hdrop` is valid and `index` is below the count just read.
        let length: u32 = unsafe { DragQueryFileW(hdrop, index, None) };
        // What:     `buffer` holds the path plus its terminating NUL.
        // Why:      `DragQueryFileW` writes that terminator into the buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = new Uint16Array(length + 1);
        // ```
        let mut buffer: Vec<u16> =
            vec![0u16; usize::try_from(length).unwrap_or(0).saturating_add(1)];
        // What:     `copied` is the number of UTF-16 units copied without the terminator.
        // Why:      Truncating the buffer to that count drops only the terminator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const copied = dragQueryFileW(hdrop, index, buffer);
        // ```
        // SAFETY: the buffer is long enough for the path and its terminator.
        let copied: u32 = unsafe { DragQueryFileW(hdrop, index, Some(&mut buffer)) };
        // What:     `copied_size` widens the copied count for slicing the vector.
        // Why:      A slice length has the host's `usize` width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const copiedSize = copied;
        // ```
        let copied_size: usize = usize::try_from(copied).unwrap_or(usize::MAX);
        if copied_size > buffer.len() {
            // What:     Returns a refusal when Windows reported more units than fit.
            // Why:      A truncated path must never be handed on as if it were whole.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('Windows returned more path units than its own length reported');
            // ```
            return Err(
                "Windows returned more path units than its own length reported".to_string(),
            );
        }
        // What:     Keeps exactly the copied UTF-16 units.
        // Why:      The terminator is not part of the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buffer.length = copiedSize;
        // ```
        buffer.truncate(copied_size);
        // What:     `text` is the operating-system string built from those exact units.
        // Why:      Lone surrogates survive because no UTF-8 conversion happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = String.fromCharCode(...buffer);
        // ```
        let text: OsString = OsString::from_wide(&buffer);
        // What:     Adds the owned path to the result list.
        // Why:      The list keeps Explorer's order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push(text);
        // ```
        paths.push(PathBuf::from(text));
    }
    // What:     Returns the copied paths in Explorer's order.
    // Why:      The caller hands this one list to the existing delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return paths;
    // ```
    return Ok(paths);
}

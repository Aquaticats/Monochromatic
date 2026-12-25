//! Tests of the drop target COM object and its path extraction.
//! Each drop reaches one `IDropTarget::Drop` call with a fake COM data object holding `CF_HDROP` memory.

/// Imports the owned operating-system string.
/// What:
///     `OsString` is an owned operating-system string,
///     the sibling of the borrowed `OsStr` and of `String`.
/// Why:
///     The lone-surrogate fixture builds a path from raw UTF-16 units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;
/// Imports the UTF-16 extension methods on Windows strings.
/// What:
///     `OsStrExt::encode_wide` reads a path's exact UTF-16 units;
///     `OsStringExt::from_wide` builds an owned string from such units.
/// Why:
///     The tests compare exact units and build a lone-surrogate path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node: String.fromCharCode and string.charCodeAt.
/// ```
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The drop object delivers owned path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared owner,
/// mutex and message channel.
/// What:
///     `Arc` shares the test delivery callback across threads;
///     `Mutex` makes the channel sender shareable across threads;
///     `mpsc` carries the delivered path list to the test thread.
/// Why:
///     `IDropTarget::Drop` calls the delivery callback synchronously on the calling thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: queue one array from the callback to the test.
/// ```
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;
/// Imports the time bound for receiving a delivered list.
/// What:
///     `Duration` is a length of time.
/// Why:
///     A broken callback must fail the test instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;
/// Imports the manual-drop wrapper for the medium's optional release object.
/// What:
///     `ManuallyDrop` keeps the value's bytes without running its destructor;
///     `size_of` measures the DROPFILES header in bytes.
/// Why:
///     `STGMEDIUM` stores its optional COM owner in `ManuallyDrop`,
///     and the test writes the DROPFILES header of that measured size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native struct memory layout helpers.
/// ```
use std::mem::{
    ManuallyDrop,
    size_of,
};

/// Imports the COM interface implementation attribute and core types.
/// What:
///     `implement` generates the COM vtable for the fake data object;
///     `Ref` is the borrowed COM interface argument wrapper;
///     `BOOL` is Win32's 32-bit boolean;
///     `Error` is the Windows failure value;
///     `HRESULT` is the COM result code.
/// Why:
///     The tests implement `IDataObject` in process so `Drop` receives a real COM interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native COM support types.
/// ```
use windows_core::{
    implement,
    BOOL,
    Error,
    HRESULT,
    Ref,
};
/// Imports the Win32 error codes and point structures.
/// What:
///     `E_NOTIMPL` refuses unused data-object methods;
///     `E_POINTER` refuses a null format pointer;
///     `POINT` is the zero drag point written in the DROPFILES header;
///     `POINTL` is the zero drop point passed to `IDropTarget::Drop`;
///     `S_OK` accepts the CF_HDROP format query.
/// Why:
///     The fake data object and the drop call need these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native POINT types and HRESULT constants.
/// ```
use windows::Win32::Foundation::{
    E_NOTIMPL,
    E_POINTER,
    POINT,
    POINTL,
    S_OK,
};
/// Imports the COM data-object interfaces and medium types.
/// What:
///     `IDataObject` is the object `Drop` receives;
///     `IDataObject_Impl` is the trait the fake implements;
///     `IAdviseSink` and `IEnumFORMATETC` and `IEnumSTATDATA` appear in unused trait methods;
///     `FORMATETC` describes the requested clipboard format;
///     `STGMEDIUM` and its `STGMEDIUM_0` union hold the returned global memory;
///     `DVASPECT_CONTENT` and `TYMED_HGLOBAL` name the format's aspect and storage.
/// Why:
///     The fake returns a real `CF_HDROP` medium through the COM interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native COM data-object interfaces and structs.
/// ```
use windows::Win32::System::Com::{
    DVASPECT_CONTENT,
    FORMATETC,
    IAdviseSink,
    IDataObject,
    IDataObject_Impl,
    IEnumFORMATETC,
    IEnumSTATDATA,
    STGMEDIUM,
    STGMEDIUM_0,
    TYMED_HGLOBAL,
};
/// Imports the hidden global-memory allocation calls.
/// What:
///     `GlobalAlloc` allocates the DROPFILES block;
///     `GlobalLock` and `GlobalUnlock` give temporary access to it;
///     `GMEM_MOVEABLE` and `GMEM_ZEROINIT` ask for movable zeroed memory.
/// Why:
///     `CF_HDROP` data travels in a Win32 HGLOBAL block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 global memory allocation calls.
/// ```
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE,
    GMEM_ZEROINIT,
    GlobalAlloc,
    GlobalLock,
    GlobalUnlock,
};
/// Imports the drop format and effect values.
/// What:
///     `CF_HDROP` is the clipboard format for file-path lists;
///     `DROPEFFECT` is the effect value `Drop` writes;
///     `DROPEFFECT_COPY` is the copy effect the target asks for;
///     `IDropTarget` is the COM interface under test.
/// Why:
///     The tests feed a CF_HDROP object to a real `IDropTarget` object and read its effect answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native drop-target interface and clipboard format.
/// ```
use windows::Win32::System::Ole::{
    CF_HDROP,
    DROPEFFECT,
    DROPEFFECT_COPY,
    IDropTarget,
};
/// Imports the modifier-key state type.
/// What:
///     `MODIFIERKEYS_FLAGS` is Win32's mouse and keyboard state bit set.
/// Why:
///     `IDropTarget::Drop` takes one even though the target ignores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModifierKeysFlags = number;
/// ```
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
/// Imports the shell's DROPFILES header type.
/// What:
///     `DROPFILES` is the header at the start of an `HDROP` global-memory block;
///     `pFiles` is the offset of the first path unit;
///     `fWide` marks the paths as UTF-16.
/// Why:
///     The fake data object writes this header before the path units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DropFiles = { pFiles: number; pt: Point; fNC: number; fWide: number };
/// ```
use windows::Win32::UI::Shell::DROPFILES;

/// Imports the drop target under test and its delivery callback type.
/// What:
///     `DropTarget` is the struct whose generated COM object the tests call;
///     `DropDeliver` is the callback receiving the dropped path list.
/// Why:
///     Calling the real `Drop` vtable method tests extraction and delivery together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DropDeliver, DropTarget } from './drop_target';
/// ```
use super::{
    DropDeliver,
    DropTarget,
};

/// What:
///     `TWENTY_FILES` is the number of songs Explorer starts separately in the command-line case.
/// Why:
///     One drop must carry the same twenty songs in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWENTY_FILES = 20;
/// ```
const TWENTY_FILES: usize = 20;
/// What:
///     `TWO_THOUSAND_FILES` is a large selection beyond the command-line limit.
/// Why:
///     One drop must carry all two thousand paths without splitting or truncating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWO_THOUSAND_FILES = 2000;
/// ```
const TWO_THOUSAND_FILES: usize = 2000;
/// What:
///     `LONG_NAME_REPEAT` is how many `a` letters the over-260-unit name repeats.
/// Why:
///     It proves the reader sizes its buffer instead of stopping at MAX_PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_NAME_REPEAT = 400;
/// ```
const LONG_NAME_REPEAT: usize = 400;
/// What:
///     `LONE_HIGH_SURROGATE` is one unpaired UTF-16 high-surrogate code unit.
/// Why:
///     NTFS names can hold it and UTF-8 conversion would replace it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONE_HIGH_SURROGATE = 0xd800;
/// ```
const LONE_HIGH_SURROGATE: u16 = 0xD800;
/// What:
///     `LONE_LOW_SURROGATE` is one unpaired UTF-16 low-surrogate code unit.
/// Why:
///     It checks the other half of a lone surrogate pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONE_LOW_SURROGATE = 0xdc00;
/// ```
const LONE_LOW_SURROGATE: u16 = 0xDC00;

/// What:
///     `FakeDropData` is an in-process COM `IDataObject` holding a fixed UTF-16 path list.
/// Why:
///     It supplies a real `CF_HDROP` medium to the drop target without Explorer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeDropData implements IDataObject { constructor(private paths: number[][]) {} }
/// ```
#[expect(clippy::shadow_reuse, reason = "the windows implement macro generates a binding beside the interface name it expands")]
#[implement(IDataObject)]
struct FakeDropData {
    /// Each path as its exact UTF-16 code units.
    paths: Vec<Vec<u16>>,
}

/// What:
///     `build_hdrop` allocates one `HDROP` global-memory block holding `paths`.
///     `paths` is a borrow of each path's exact UTF-16 code units.
/// Why:
///     The fake data object returns this medium for the `CF_HDROP` format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildHdrop(paths: number[][]): StgMedium { ... }
/// ```
fn build_hdrop(paths: &[Vec<u16>]) -> windows_core::Result<STGMEDIUM> {
    // What:     `header_size` is the DROPFILES header's byte size.
    // Why:      `pFiles` names the offset where the first path unit starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerSize = sizeof(DROPFILES);
    // ```
    let header_size: usize = size_of::<DROPFILES>();
    // What:     `unit_count` counts every path's units and NUL plus the final list NUL.
    // Why:      The global block must hold all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let unitCount = 1;
    // for (const path of paths) unitCount += path.length + 1;
    // ```
    let mut unit_count: usize = 1;
    for path in paths {
        unit_count = unit_count.saturating_add(path.len()).saturating_add(1);
    }
    // What:     `byte_count` is the header plus two bytes per UTF-16 unit.
    // Why:      `GlobalAlloc` takes a byte count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byteCount = headerSize + unitCount * 2;
    // ```
    let byte_count: usize = header_size.saturating_add(unit_count.saturating_mul(2));
    // What:     `handle` is the allocated movable zeroed global block.
    // Why:      `CF_HDROP` transfers an HGLOBAL to the consumer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = globalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, byteCount);
    // ```
    // SAFETY: the allocation size covers the header and every path unit.
    let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, byte_count) }?;
    // What:     `memory` points at the block's first byte.
    // Why:      The header and units are written through it before unlocking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const memory = globalLock(handle);
    // ```
    // SAFETY: the handle came from a successful GlobalAlloc.
    let memory = unsafe { GlobalLock(handle) };
    if memory.is_null() {
        // What:     Returns the thread's memory failure when locking returned null.
        // Why:      An unlocked allocation cannot be written safely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('GlobalLock failed');
        // ```
        return Err(Error::from_thread());
    }
    // What:     `bytes` addresses the block as bytes for the header copy.
    // Why:      The header is a packed byte structure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = memory as Uint8Array;
    // ```
    let bytes: *mut u8 = memory.cast::<u8>();
    // What:     `header` marks the wide UTF-16 path list at the measured offset.
    // Why:      `DragQueryFileW` reads this header to find the first path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = { pFiles: headerSize, pt: {x:0,y:0}, fNC: false, fWide: true };
    // ```
    let header: DROPFILES = DROPFILES {
        pFiles: u32::try_from(header_size).unwrap_or(u32::MAX),
        pt: POINT { x: 0, y: 0 },
        fNC: BOOL(0),
        fWide: BOOL(1),
    };
    // What:     Copies the header bytes to the start of the block.
    // Why:      The shell's reader expects the DROPFILES layout there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeStruct(bytes, header);
    // ```
    // SAFETY: the allocation holds at least `header_size` bytes and header is initialized.
    unsafe {
        std::ptr::copy_nonoverlapping(
            (&header as *const DROPFILES).cast::<u8>(),
            bytes,
            header_size,
        );
    }
    // What:     `units_pointer` points where the UTF-16 path list begins.
    // Why:      Units are written one after another with NUL separators.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unitsPointer = bytes + headerSize;
    // ```
    // SAFETY: the allocation holds the header plus every unit.
    let units_pointer: *mut u16 = unsafe { bytes.add(header_size) }.cast::<u16>();
    // What:     `at` is the next unit index in the path region.
    // Why:      Each path's units and NUL advance it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    for path in paths {
        for unit in path {
            // What:     Writes one path unit at the current index.
            // Why:      The block keeps exact UTF-16 units, surrogates included.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unitsPointer[at] = unit;
            // ```
            // SAFETY: `at` stays inside the allocated unit region.
            unsafe {
                *units_pointer.add(at) = *unit;
            }
            at = at.saturating_add(1);
        }
        // What:     Skips the zero-initialized NUL that ends this path.
        // Why:      `DROPFILES` separates paths by NUL units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at += 1;
        // ```
        at = at.saturating_add(1);
    }
    // What:     Unlocks the block after the writes.
    // Why:      The handle is then handed to the COM medium.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // globalUnlock(handle);
    // ```
    // SAFETY: the handle is the one locked above.
    let _ = unsafe { GlobalUnlock(handle) };
    // What:     Wraps the block as the medium returned from GetData.
    // Why:      `ReleaseStgMedium` will free this block after the target copies its paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { tymed: TYMED_HGLOBAL, u: { hGlobal: handle }, pUnkForRelease: null };
    // ```
    return Ok(STGMEDIUM {
        tymed: u32::try_from(TYMED_HGLOBAL.0).unwrap_or(0),
        u: STGMEDIUM_0 { hGlobal: handle },
        pUnkForRelease: ManuallyDrop::new(None),
    });
}

/// What:
///     `FakeDropData` implements the data-object methods the drop target does not use.
/// Why:
///     `IDropTarget` only calls `GetData` for `CF_HDROP`;
///     the rest refuse politely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // FakeDropData method implementations.
/// ```
impl IDataObject_Impl for FakeDropData_Impl {
    /// What:
    ///     `GetData` returns a fresh CF_HDROP medium when the requested format matches.
    /// Why:
    ///     The drop target asks for exactly that format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getData(formatRef) { check format; return buildHdrop(this.paths); }
    /// ```
    fn GetData(&self, pformatetcin: *const FORMATETC) -> windows_core::Result<STGMEDIUM> {
        if pformatetcin.is_null() {
            // What:     Refuses a null format description.
            // Why:      There is no requested format to read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw E_POINTER;
            // ```
            return Err(Error::from(E_POINTER));
        }
        // What:     `format` borrows Explorer's requested format description.
        // Why:      The fake answers only CF_HDROP content in global memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const format = *formatRef;
        // ```
        // SAFETY: the caller passed a non-null pointer to one FORMATETC.
        let format: &FORMATETC = unsafe { &*pformatetcin };
        let wanted: bool = format.cfFormat == CF_HDROP.0
            && format.dwAspect == DVASPECT_CONTENT.0
            && format.tymed & u32::try_from(TYMED_HGLOBAL.0).unwrap_or(0) != 0;
        if !wanted {
            // What:     Refuses every format except CF_HDROP content in global memory.
            // Why:      The target asks only for that one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw E_NOTIMPL;
            // ```
            return Err(Error::new(E_NOTIMPL, "this fake data object holds only CF_HDROP"));
        }
        // What:     Returns the freshly allocated path block.
        // Why:      The target releases this medium after copying its paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return buildHdrop(this.paths);
        // ```
        return build_hdrop(&self.paths);
    }

    /// What:
    ///     `GetDataHere` refuses because the drop target uses `GetData`.
    /// Why:
    ///     No caller in this test asks for in-place medium filling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getDataHere(format, medium) { throw E_NOTIMPL; }
    /// ```
    fn GetDataHere(
        &self,
        _pformatetc: *const FORMATETC,
        _pmedium: *mut STGMEDIUM,
    ) -> windows_core::Result<()> {
        // What:     Returns E_NOTIMPL.
        // Why:      The fake supports only GetData.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "GetDataHere is not implemented"));
    }

    /// What:
    ///     `QueryGetData` accepts CF_HDROP and refuses other formats.
    /// Why:
    ///     COM callers may ask whether the path format is available before fetching it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queryGetData(formatRef) { return format.cfFormat === CF_HDROP ? S_OK : E_NOTIMPL; }
    /// ```
    fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
        if pformatetc.is_null() {
            // What:     Returns E_POINTER for a null format pointer.
            // Why:      No format is present to test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return E_POINTER;
            // ```
            return E_POINTER;
        }
        // What:     `format` borrows the requested format.
        // Why:      Only CF_HDROP is offered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const format = *formatRef;
        // ```
        // SAFETY: the caller passed a non-null pointer to one FORMATETC.
        let format: &FORMATETC = unsafe { &*pformatetc };
        if format.cfFormat == CF_HDROP.0 {
            // What:     Answers S_OK for CF_HDROP.
            // Why:      That is the format this fake holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return S_OK;
            // ```
            return S_OK;
        }
        // What:     Answers E_NOTIMPL for any other format.
        // Why:      The fake holds no other data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return E_NOTIMPL;
        // ```
        return E_NOTIMPL;
    }

    /// What:
    ///     `GetCanonicalFormatEtc` refuses because no canonical form is needed.
    /// Why:
    ///     The target never asks for another arrangement of this format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getCanonicalFormatEtc(input, output) { return E_NOTIMPL; }
    /// ```
    fn GetCanonicalFormatEtc(
        &self,
        _pformatectin: *const FORMATETC,
        _pformatectout: *mut FORMATETC,
    ) -> HRESULT {
        // What:     Returns E_NOTIMPL.
        // Why:      There is no second canonical format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return E_NOTIMPL;
        // ```
        return E_NOTIMPL;
    }

    /// What:
    ///     `SetData` refuses writes to the fake data object.
    /// Why:
    ///     The object only supplies the fixed test path list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setData(format, medium, release) { throw E_NOTIMPL; }
    /// ```
    fn SetData(
        &self,
        _pformatetc: *const FORMATETC,
        _pmedium: *const STGMEDIUM,
        _frelease: BOOL,
    ) -> windows_core::Result<()> {
        // What:     Returns E_NOTIMPL.
        // Why:      The fake is read-only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "SetData is not implemented"));
    }

    /// What:
    ///     `EnumFormatEtc` refuses because the target never enumerates formats.
    /// Why:
    ///     Only GetData for CF_HDROP is exercised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// enumFormatEtc(direction) { throw E_NOTIMPL; }
    /// ```
    fn EnumFormatEtc(&self, _dwdirection: u32) -> windows_core::Result<IEnumFORMATETC> {
        // What:     Returns E_NOTIMPL.
        // Why:      The test has no format enumerator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "EnumFormatEtc is not implemented"));
    }

    /// What:
    ///     `DAdvise` refuses because the fake has no change notifications.
    /// Why:
    ///     A dropped path list never changes after it arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dAdvise(format, flags, sink) { throw E_NOTIMPL; }
    /// ```
    fn DAdvise(
        &self,
        _pformatetc: *const FORMATETC,
        _advf: u32,
        _padvsink: Ref<'_, IAdviseSink>,
    ) -> windows_core::Result<u32> {
        // What:     Returns E_NOTIMPL.
        // Why:      No advise sink is supported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "DAdvise is not implemented"));
    }

    /// What:
    ///     `DUnadvise` refuses because no notification was ever registered.
    /// Why:
    ///     The complement of the refused DAdvise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dUnadvise(connection) { throw E_NOTIMPL; }
    /// ```
    fn DUnadvise(&self, _dwconnection: u32) -> windows_core::Result<()> {
        // What:     Returns E_NOTIMPL.
        // Why:      There is no advise connection to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "DUnadvise is not implemented"));
    }

    /// What:
    ///     `EnumDAdvise` refuses because there are no advise connections.
    /// Why:
    ///     The complement of the refused DAdvise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// enumDAdvise() { throw E_NOTIMPL; }
    /// ```
    fn EnumDAdvise(&self) -> windows_core::Result<IEnumSTATDATA> {
        // What:     Returns E_NOTIMPL.
        // Why:      There is no advise enumerator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw E_NOTIMPL;
        // ```
        return Err(Error::new(E_NOTIMPL, "EnumDAdvise is not implemented"));
    }
}

/// What:
///     `path_from_units` builds one path from exact UTF-16 code units.
///     `units` is a borrowed slice of those units.
/// Why:
///     Test fixtures with lone surrogates cannot be written as UTF-8 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFromUnits(units: number[]): string { return String.fromCharCode(...units); }
/// ```
fn path_from_units(units: &[u16]) -> PathBuf {
    // What:     `text` is the operating-system string built from the units.
    // Why:      `PathBuf` wraps an owned `OsString`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = String.fromCharCode(...units);
    // ```
    let text: OsString = OsString::from_wide(units);
    // What:     Returns the owned path.
    // Why:      The drop target's result is a list of owned paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return PathBuf::from(text);
}

/// What:
///     `units_of` gives one path's exact UTF-16 code units.
/// Why:
///     Comparing units proves lone surrogates were not replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitsOf(path: string): number[] { return Array.from(path, c => c.charCodeAt(0)); }
/// ```
fn units_of(path: &Path) -> Vec<u16> {
    // What:     Collects the path's wide units.
    // Why:      The exact unit list is compared with the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...path].map((c) => c.charCodeAt(0));
    // ```
    return path.as_os_str().encode_wide().collect();
}

/// What:
///     `utf16` encodes a Rust string as UTF-16 units for a fixture path.
/// Why:
///     The fake data object takes units rather than text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const utf16 = (text: string): number[] => Array.from(text, c => c.charCodeAt(0));
/// ```
fn utf16(text: &str) -> Vec<u16> {
    // What:     Returns the text's UTF-16 code units.
    // Why:      Every fixture path is built in the same unit form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from(text, (c) => c.charCodeAt(0));
    // ```
    return text.encode_utf16().collect();
}

/// What:
///     `drop_once` creates one COM drop target,
///     calls its `Drop` with a fake data object holding `paths`,
///     and returns the one delivered path list.
///     `paths` is each dropped path's exact UTF-16 units.
/// Why:
///     Every test checks the whole COM drop path,
///     including the one-call delivery and effect answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dropOnce(paths: number[][]): string[] { ... }
/// ```
fn drop_once(paths: Vec<Vec<u16>>) -> Vec<PathBuf> {
    // What:     `sender` and `receiver` carry the one delivered list from the callback.
    // Why:      The test checks what the drop target handed on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel<string[]>();
    // ```
    let (sender, receiver) = mpsc::channel::<Vec<PathBuf>>();
    // What:     `shared_sender` makes the channel sender Sync for the delivery callback.
    // Why:      `DropDeliver` requires a callback shareable across threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sharedSender = { send: sender.send };
    // ```
    let shared_sender = Mutex::new(sender);
    // What:     `deliver` is the callback the drop target invokes with the path list.
    // Why:      It sends the list to the test thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deliver: DropDeliver = (paths) => sharedSender.send(paths);
    // ```
    let deliver: DropDeliver = Arc::new(move |delivered_paths| {
        // What:     Locks the shared sender for this call.
        // Why:      The mutex satisfies `Sync`; COM calls arrive synchronously here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const locked = sharedSender.lock();
        // ```
        let locked = shared_sender.lock().expect("the test sender lock is healthy");
        // What:     Sends the delivered list to the test.
        // Why:      The test compares the exact paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // locked.send(paths);
        // ```
        let _ = locked.send(delivered_paths);
    });
    // What:     `target` is the COM drop target object under test.
    // Why:      Calling its interface method exercises the generated COM vtable and Drop handler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target: IDropTarget = new DropTarget(deliver);
    // ```
    let target: IDropTarget = DropTarget { deliver }.into();
    // What:     `data` is a COM data object holding the fixture paths.
    // Why:      Drop reads its CF_HDROP medium exactly as it reads Explorer's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data: IDataObject = new FakeDropData(paths);
    // ```
    let data: IDataObject = FakeDropData { paths }.into();
    // What:     `effect` starts as a copy effect and receives Drop's answer.
    // Why:      The test checks the target answered DROPEFFECT_COPY.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let effect = DROPEFFECT_COPY;
    // ```
    let mut effect: DROPEFFECT = DROPEFFECT_COPY;
    // What:     Calls IDropTarget::Drop once with the whole fake data object.
    // Why:      This is the one call Explorer makes for a whole selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target.Drop(data, 0, {x: 0, y: 0}, effectRef);
    // ```
    // SAFETY: all COM objects and the effect slot live through the call.
    let dropped = unsafe {
        target.Drop(
            &data,
            MODIFIERKEYS_FLAGS(0),
            POINTL { x: 0, y: 0 },
            &mut effect,
        )
    };
    dropped.expect("the drop is accepted");
    assert_eq!(effect, DROPEFFECT_COPY, "the target asks for a copy effect");
    // What:     Returns the one delivered path list.
    // Why:      The test compares its exact order and units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return receiver.receiveWithin(5s);
    // ```
    return receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the drop delivers exactly one list");
}

#[test]
fn one_file_dropped_in_one_call_arrives_as_one_list() {
    // What:     `units` is one dropped song path in UTF-16 units.
    // Why:      The simplest drop carries one path in one list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = utf16('C:\\Music\\one.flac');
    // ```
    let one_units: Vec<u16> = utf16("C:\\Music\\one.flac");
    // What:     `expected` is that path as an owned value.
    // Why:      Comparing paths checks the exact text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [pathFromUnits(units)];
    // ```
    let expected: Vec<PathBuf> = vec![path_from_units(&one_units)];
    // What:     `delivered` is what Drop handed on.
    // Why:      It must be exactly the one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce([units]);
    // ```
    let delivered: Vec<PathBuf> = drop_once(vec![one_units]);
    assert_eq!(delivered, expected);
}

#[test]
fn twenty_files_dropped_in_one_call_arrive_as_one_list_in_explorer_order() {
    // What:     `order` is twenty file numbers in a non-sorted Explorer selection order.
    // Why:      Keeping this order proves the drop target neither sorts nor splits the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = [19, 0, 18, 1, ...];
    // ```
    let order: Vec<usize> = vec![
        19, 0, 18, 1, 17, 2, 16, 3, 15, 4, 14, 5, 13, 6, 12, 7, 11, 8, 10, 9,
    ];
    assert_eq!(order.len(), TWENTY_FILES);
    // What:     `paths` is the twenty paths' UTF-16 units in that order.
    // Why:      The fake data object holds exactly Explorer's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = order.map((index) => utf16(`C:\\Music\\song ${index}.flac`));
    // ```
    let paths: Vec<Vec<u16>> = order
        .iter()
        .map(|index| return utf16(&format!("C:\\Music\\song {index}.flac")))
        .collect();
    // What:     `expected` is those twenty paths in the same order.
    // Why:      The delivered list must match path for path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = paths.map((units) => pathFromUnits(units));
    // ```
    let expected: Vec<PathBuf> = paths
        .iter()
        .map(|units| return path_from_units(units))
        .collect();
    // What:     `delivered` is the one list Drop handed on.
    // Why:      All twenty paths must arrive in one call in Explorer's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce(paths);
    // ```
    let delivered: Vec<PathBuf> = drop_once(paths);
    assert_eq!(delivered, expected);
}

#[test]
fn two_thousand_files_dropped_in_one_call_arrive_as_one_list_in_explorer_order() {
    // What:     `paths` is two thousand paths whose selection order runs backwards by name.
    // Why:      The drop target must carry the whole selection without sorting or splitting it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = Array.from({length: 2000}, (_, i) => utf16(`C:\\Music\\song ${1999 - i}.flac`));
    // ```
    let paths: Vec<Vec<u16>> = (0..TWO_THOUSAND_FILES)
        .map(|place| {
            let number: usize = TWO_THOUSAND_FILES.saturating_sub(1).saturating_sub(place);
            return utf16(&format!("C:\\Music\\song {number:04}.flac"));
        })
        .collect();
    // What:     `expected` is those two thousand paths in the same order.
    // Why:      Comparing the whole list catches a cutoff, split or reorder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = paths.map((units) => pathFromUnits(units));
    // ```
    let expected: Vec<PathBuf> = paths
        .iter()
        .map(|units| return path_from_units(units))
        .collect();
    // What:     `delivered` is the one list Drop handed on.
    // Why:      It must hold all two thousand paths in Explorer's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce(paths);
    // ```
    let delivered: Vec<PathBuf> = drop_once(paths);
    assert_eq!(delivered, expected);
}

#[test]
fn a_dropped_path_with_a_lone_surrogate_keeps_its_exact_utf16_units() {
    // What:     `units` is a path with one lone high and one lone low surrogate.
    // Why:      UTF-8 conversion would replace them with U+FFFD.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [...utf16('C:\\'), 0xd800, 0x61, 0xdc00, ...utf16('.flac')];
    // ```
    let mut units: Vec<u16> = utf16("C:\\");
    units.push(LONE_HIGH_SURROGATE);
    units.extend(utf16("a"));
    units.push(LONE_LOW_SURROGATE);
    units.extend(utf16(".flac"));
    // What:     `delivered` is the one path Drop handed on.
    // Why:      Comparing its units proves no replacement happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce([units]);
    // ```
    let delivered: Vec<PathBuf> = drop_once(vec![units.clone()]);
    assert_eq!(delivered.len(), 1);
    assert_eq!(units_of(&delivered[0]), units);
}

#[test]
fn a_dropped_path_over_260_characters_arrives_whole() {
    // What:     `units` is a path longer than 260 UTF-16 units.
    // Why:      A fixed MAX_PATH buffer would truncate or refuse it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [...utf16('C:\\Music\\'), ...repeat('a', 400), ...utf16('\\long.flac')];
    // ```
    let mut units: Vec<u16> = utf16("C:\\Music\\");
    for _ in 0..LONG_NAME_REPEAT {
        units.push(u16::from(b'a'));
    }
    units.extend(utf16("\\long.flac"));
    assert!(units.len() > 260, "the fixture path exceeds the legacy path limit");
    // What:     `delivered` is the one path Drop handed on.
    // Why:      It must keep every unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce([units]);
    // ```
    let delivered: Vec<PathBuf> = drop_once(vec![units.clone()]);
    assert_eq!(delivered.len(), 1);
    assert_eq!(units_of(&delivered[0]), units);
}

#[test]
fn a_dropped_folder_arrives_as_a_path() {
    // What:     `folder_units` is one dropped folder path in UTF-16 units.
    // Why:      Explorer may drop folders as well as songs, and both are paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderUnits = utf16('C:\\Music\\Some Folder');
    // ```
    let folder_units: Vec<u16> = utf16("C:\\Music\\Some Folder");
    // What:     `expected` is that folder as an owned path.
    // Why:      The drop target hands the folder path on unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [pathFromUnits(folderUnits)];
    // ```
    let expected: Vec<PathBuf> = vec![path_from_units(&folder_units)];
    // What:     `delivered` is the one path Drop handed on.
    // Why:      It must be the folder path with no file check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = dropOnce([folderUnits]);
    // ```
    let delivered: Vec<PathBuf> = drop_once(vec![folder_units]);
    assert_eq!(delivered, expected);
}

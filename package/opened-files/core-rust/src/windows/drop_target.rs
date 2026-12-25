//! The COM drop target Explorer invokes for the player's open verb.
//!
//! Explorer asks COM for the class id registered under the verb's `DropTarget` key.
//! The class factory here builds one `IDropTarget` object for that request;
//! its `Drop` reads all paths from the data object in one call and hands them to the existing delivery.

/// Imports the C ABI void type.
/// What:
///     `c_void` is the untyped pointer target COM uses for its raw interface pointers.
/// Why:
///     `IClassFactory::CreateInstance` writes the interface pointer through `*mut *mut c_void`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CVoid = unknown;
/// ```
use std::ffi::c_void;
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each drop delivers the extracted paths as owned path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the shared owner type.
/// What:
///     `Arc` counts owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The class factory clones the delivery callback into each drop target object Explorer asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// Imports the drop paths extraction.
/// What:
///     `paths_from_data_object` copies every path out of Explorer's `IDataObject` in order.
/// Why:
///     `Drop` needs one list already in Explorer's order and exact UTF-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathsFromDataObject } from './drop_target_paths';
/// ```
use super::drop_target_paths::paths_from_data_object;
/// Imports the COM class-factory interface and its implementation trait.
/// What:
///     `IClassFactory` is the COM object that builds one target per request;
///     `IClassFactory_Impl` is the Rust side whose methods the generated vtable calls.
/// Why:
///     `CoRegisterClassObject` takes a class factory object for the player's class id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface IClassFactory { createInstance(riid: Guid): unknown; }
/// ```
use windows::Win32::System::Com::{
    IClassFactory,
    IClassFactory_Impl,
};
/// Imports the COM data-object interface.
/// What:
///     `IDataObject` is the object whose `CF_HDROP` data holds the selected paths.
/// Why:
///     `IDropTarget::Drop` receives one `IDataObject` holding the whole selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface IDataObject { getData(format: FormatEtc): StgMedium; }
/// ```
use windows::Win32::System::Com::IDataObject;
/// Imports the drop-target interface and drop effect type.
/// What:
///     `IDropTarget` is COM's drop interface with `DragEnter`,
/// `DragOver`,
/// `DragLeave` and `Drop`;
///     `DROPEFFECT` says what should happen to the dropped data;
///     `DROPEFFECT_COPY` asks Explorer to leave the originals in place.
/// Why:
///     Explorer calls these methods for the verb registered as a `DropTarget`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface IDropTarget { drop(data: IDataObject, effect: number): void; }
/// ```
use windows::Win32::System::Ole::{
    DROPEFFECT,
    DROPEFFECT_COPY,
    IDropTarget,
    IDropTarget_Impl,
};
/// Imports the mouse-key-state flags type used by the drop interface.
/// What:
///     `MODIFIERKEYS_FLAGS` is Win32's bit set of Shift,
/// `Ctrl` and mouse-button state.
/// Why:
///     `DragEnter`,
/// `DragOver` and `Drop` take it even when this target ignores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModifierKeysFlags = number;
/// ```
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
/// Imports the point structure and Win32 error codes.
/// What:
///     `POINTL` is a 32-bit point in screen coordinates;
///     `CLASS_E_NOAGGREGATION` refuses a request to aggregate the object;
///     `E_FAIL` is the generic failure code for an unreadable drop;
///     `E_POINTER` is the null-output-pointer failure code.
/// Why:
///     Explorer passes a drop point,
/// and the class factory and drop methods need precise COM failure codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native POINTL and HRESULT constants.
/// ```
use windows::Win32::Foundation::{
    CLASS_E_NOAGGREGATION,
    E_FAIL,
    E_POINTER,
    POINTL,
};
/// Imports the COM base interface and core helpers.
/// What:
///     `IUnknown` is every COM object's base interface;
///     `Interface` exposes `query` and `as_raw`;
///     `Ref` is the borrowed interface parameter wrapper;
///     `GUID` is a COM class or interface identifier;
///     `BOOL` is Win32's 32-bit boolean;
///     `Error` is the Windows error value;
///     `implement` generates the COM vtable for the two structs below.
/// Why:
///     The class factory and drop target are COM objects created in this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GUID } from 'windows';
/// ```
use windows_core::{
    implement,
    Error,
    GUID,
    Interface,
    IUnknown,
    Ref,
    BOOL,
};

/// What:
///     `DROP_TARGET_CLASS_ID` is the string form of the one class id
///     the running player registers and the setup file writes under `LocalServer32`.
/// Why:
///     The setup file and the program must name the same COM class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DROP_TARGET_CLASS_ID = '{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}';
/// ```
pub const DROP_TARGET_CLASS_ID: &str = "{8F3B0F9E-6A5C-4D7E-9B35-2C4A7D1E6F20}";

/// What:
///     `DROP_TARGET_CLASS_GUID` is the same class id in the binary form COM calls take.
/// Why:
///     `CoRegisterClassObject` takes a pointer to a `GUID`,
///     and building it as a constant avoids parsing the string on every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DROP_TARGET_CLASS_GUID = parseGuid(DROP_TARGET_CLASS_ID);
/// ```
pub(crate) const DROP_TARGET_CLASS_GUID: GUID =
    GUID::from_u128(0x8f3b0f9e_6a5c_4d7e_9b35_2c4a7d1e6f20);

/// What:
///     `DropDeliver` is the one callback every drop hands its path list to.
/// Why:
///     The running player's holder delivery and the -Embedding server's first-drop channel both fit it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DropDeliver = (paths: string[]) => void;
/// ```
pub(crate) type DropDeliver = Arc<dyn Fn(Vec<PathBuf>) + Send + Sync>;

/// What:
///     `DropTarget` implements `IDropTarget` for one COM request.
/// Why:
///     Explorer receives this object from the class factory and calls `Drop` on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DropTarget implements IDropTarget { constructor(private deliver: DropDeliver) {} }
/// ```
#[expect(clippy::shadow_reuse, reason = "the windows implement macro generates a binding beside the interface name it expands")]
#[implement(IDropTarget)]
pub(super) struct DropTarget {
    /// The callback that takes one dropped path list.
    pub(super) deliver: DropDeliver,
}

/// What:
///     `DropTarget_Impl` is the COM object `#[implement(IDropTarget)]` generates around `DropTarget`.
/// Why:
///     The generated vtable calls the four methods below on this wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Generated COM wrapper around DropTarget.
/// ```
impl IDropTarget_Impl for DropTarget_Impl {
    /// What:
    ///     `DragEnter` accepts Explorer's simulated drag by asking for a copy effect.
    /// Why:
    ///     The shell asks whether this target accepts the selection before it calls `Drop`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dragEnter(data, keys, point, effectRef) { *effectRef = DROPEFFECT_COPY; }
    /// ```
    fn DragEnter(
        &self,
        pdataobj: Ref<'_, IDataObject>,
        grfkeystate: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows_core::Result<()> {
        // What:     Ignores the unused key state and point.
        // Why:      The open verb drops files, not a window drag position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void grfkeystate; void pt; void pdataobj;
        // ```
        let _ = (grfkeystate, pt, pdataobj);
        // What:     Marks the effect as copy and returns success.
        // Why:      Explorer then proceeds to call Drop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return setCopyEffect(pdweffect);
        // ```
        return set_copy_effect(pdweffect);
    }

    /// What:
    ///     `DragOver` keeps asking for a copy effect while the simulated drag moves.
    /// Why:
    ///     Windows expects every drag step to answer with an allowed effect.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dragOver(keys, point, effectRef) { *effectRef = DROPEFFECT_COPY; }
    /// ```
    fn DragOver(
        &self,
        grfkeystate: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows_core::Result<()> {
        // What:     Ignores the unused key state and point.
        // Why:      The effect is always copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void grfkeystate; void pt;
        // ```
        let _ = (grfkeystate, pt);
        // What:     Marks the effect as copy and returns success.
        // Why:      Explorer can complete the simulated drop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return setCopyEffect(pdweffect);
        // ```
        return set_copy_effect(pdweffect);
    }

    /// What:
    ///     `DragLeave` returns success without doing anything.
    /// Why:
    ///     The verb's simulated drag always completes with `Drop`;
    ///     a cancelled drag leaves no files to hand on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dragLeave() { return; }
    /// ```
    fn DragLeave(&self) -> windows_core::Result<()> {
        // What:     Returns success for the empty leave.
        // Why:      The target holds no drag state to clear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `Drop` reads every path from `pdataobj` in one call,
    ///     hands that one list to `deliver`,
    ///     and asks for a copy effect.
    /// Why:
    ///     Explorer gives all selected files here without starting one process for each file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop(data, keys, point, effectRef) {
    ///   const paths = pathsFromDataObject(data);
    ///   this.deliver(paths);
    ///   *effectRef = DROPEFFECT_COPY;
    /// }
    /// ```
    fn Drop(
        &self,
        pdataobj: Ref<'_, IDataObject>,
        grfkeystate: MODIFIERKEYS_FLAGS,
        pt: &POINTL,
        pdweffect: *mut DROPEFFECT,
    ) -> windows_core::Result<()> {
        // What:     Ignores the unused key state and point.
        // Why:      The open verb has no drop position to act on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void grfkeystate; void pt;
        // ```
        let _ = (grfkeystate, pt);
        // What:     `data` borrows the data object or returns the COM pointer failure.
        // Why:      A null data object has no paths to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const data = pdataobj.ok();
        // ```
        let data: &IDataObject = pdataobj.ok()?;
        // What:     `paths` is the whole selection in Explorer's order and exact UTF-16.
        // Why:      The existing delivery takes one path list per open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths = pathsFromDataObject(data);
        // ```
        let paths: Vec<PathBuf> = match paths_from_data_object(data) {
            Ok(found) => found,
            Err(reason) => {
                // What:     Logs why a drop's data object could not be read.
                // Why:      The trial log and a bug report name the failed format or path read.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.warn(reason);
                // ```
                tracing::warn!(%reason, "a dropped data object could not be read");
                // What:     Returns a COM failure with that reason.
                // Why:      Explorer learns the drop was not accepted.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error(reason);
                // ```
                return Err(Error::new(E_FAIL, reason));
            }
        };
        // What:     `files` records the list length for the log.
        // Why:      The trial log shows one drop carried all twenty songs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = paths.length;
        // ```
        let files: usize = paths.len();
        // What:     Hands this one list to the existing delivery callback.
        // Why:      The running player queues it or the -Embedding server sends it on without a second gather.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (self.deliver)(paths);
        // ```
        (self.deliver)(paths);
        // What:     Logs the accepted drop.
        // Why:      The trial log names the one call that carried the selection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.debug(`accepted ${files} dropped files in one call`);
        // ```
        tracing::debug!(files, "a dropped selection arrived in one call");
        // What:     Marks the effect as copy and returns success.
        // Why:      Explorer records the verb as completed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return setCopyEffect(pdweffect);
        // ```
        return set_copy_effect(pdweffect);
    }
}

/// What:
///     `set_copy_effect` writes `DROPEFFECT_COPY` through Explorer's effect pointer.
/// Why:
///     Every `IDropTarget` method that takes an effect must answer with one allowed effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setCopyEffect(effectRef: number | null): void { if (!effectRef) throw new Error('null effect'); *effectRef = DROPEFFECT_COPY; }
/// ```
fn set_copy_effect(effect: *mut DROPEFFECT) -> windows_core::Result<()> {
    if effect.is_null() {
        // What:     Returns E_POINTER for the null effect pointer.
        // Why:      COM callers must pass a writable effect slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('E_POINTER');
        // ```
        return Err(Error::from(E_POINTER));
    }
    // What:     Writes the copy effect through Explorer's pointer.
    // Why:      The player opens the dropped files without moving or deleting them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // *effectRef = DROPEFFECT_COPY;
    // ```
    // SAFETY: the pointer was checked non-null and COM provides a writable slot.
    unsafe {
        *effect = DROPEFFECT_COPY;
    }
    // What:     Returns success.
    // Why:      Explorer accepts the method's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `DropTargetClassFactory` implements `IClassFactory` for the player's drop target class id.
/// Why:
///     COM asks this factory for a new `IDropTarget` object for each drop request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DropTargetClassFactory implements IClassFactory { constructor(private deliver: DropDeliver) {} }
/// ```
#[expect(clippy::shadow_reuse, reason = "the windows implement macro generates a binding beside the interface name it expands")]
#[implement(IClassFactory)]
pub(crate) struct DropTargetClassFactory {
    /// The callback every created drop target receives.
    deliver: DropDeliver,
}

/// Methods of `DropTargetClassFactory`.
impl DropTargetClassFactory {
    /// What:
    ///     `new` stores the delivery callback in a new class factory.
    ///     `deliver` is the callback the factory clones into each drop target object.
    /// Why:
    ///     The server thread builds one factory before registering the class object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(deliver: DropDeliver): DropTargetClassFactory { return new DropTargetClassFactory(deliver); }
    /// ```
    pub(crate) fn new(deliver: DropDeliver) -> DropTargetClassFactory {
        // What:     Returns the factory holding the callback.
        // Why:      Every COM request reaches the same delivery.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { deliver };
        // ```
        return DropTargetClassFactory { deliver };
    }
}

/// What:
///     `DropTargetClassFactory_Impl` is the COM object `#[implement(IClassFactory)]` generates.
/// Why:
///     COM calls `CreateInstance` and `LockServer` through its vtable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Generated COM wrapper around DropTargetClassFactory.
/// ```
impl IClassFactory_Impl for DropTargetClassFactory_Impl {
    /// What:
    ///     `CreateInstance` builds one `IDropTarget` object and returns the interface `riid` names.
    ///     `punkouter` must be null because the player's objects are not aggregated;
    ///     `riid` names the interface Explorer asks for;
    ///     `ppvobject` receives the counted interface pointer.
    /// Why:
    ///     Explorer obtains the drop target COM object through this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// createInstance(outer, riid, ppvObject) {
    ///   if (outer !== null) throw CLASS_E_NOAGGREGATION;
    ///   const target = new DropTarget(this.deliver);
    ///   return queryInterface(target, riid, ppvObject);
    /// }
    /// ```
    fn CreateInstance(
        &self,
        punkouter: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> windows_core::Result<()> {
        if !punkouter.is_null() {
            // What:     Refuses an aggregation request.
            // Why:      This class factory creates standalone objects only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw CLASS_E_NOAGGREGATION;
            // ```
            return Err(Error::from(CLASS_E_NOAGGREGATION));
        }
        // What:     `target` is one new COM drop target sharing the delivery callback.
        // Why:      Explorer gets its own interface reference from this object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = new DropTarget(this.deliver);
        // ```
        let target: IDropTarget = DropTarget {
            deliver: Arc::clone(&self.deliver),
        }
        .into();
        // What:     `unknown` views the target through its base COM interface.
        // Why:      `query` asks for whatever interface id Explorer passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unknown = target as IUnknown;
        // ```
        let unknown: IUnknown = target.into();
        // What:     `queried` is the COM QueryInterface result.
        // Why:      It writes the counted pointer for `riid` into Explorer's output slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queried = queryInterface(unknown, riid, ppvobject);
        // ```
        // SAFETY: Explorer passed a writable interface-pointer slot for this call.
        let queried: windows_core::HRESULT = unsafe { unknown.query(riid, ppvobject) };
        // What:     Converts the HRESULT into success or an error.
        // Why:      Explorer receives the standard COM result for its request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return queried.ok();
        // ```
        return queried.ok();
    }

    /// What:
    ///     `LockServer` accepts COM's lock request without changing the process lifetime.
    ///     `_flock` is true to keep the server alive or false to release it.
    /// Why:
    ///     The player's own window or the -Embedding timeout decides when the process ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockServer(flock: boolean) { return; }
    /// ```
    fn LockServer(&self, _flock: BOOL) -> windows_core::Result<()> {
        // What:     Returns success without holding a separate reference count.
        // Why:      The process lives while the player runs or until the -Embedding wait ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// Tests of the drop target COM object and its data extraction.
/// Role of this sidecar:
/// one,
/// twenty and two thousand paths in one call,
/// a lone surrogate,
/// a long path and a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './drop_target_tests';
/// ```
#[cfg(test)]
#[path = "drop_target_tests.rs"]
mod tests;

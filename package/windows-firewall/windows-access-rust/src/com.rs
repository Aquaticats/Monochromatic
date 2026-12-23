//! COM apartment setup and small Win32 result translation helpers.
//!
//! # Related
//!
//! - `error.rs` holds the crate's single error value.
//! - `firewall_properties_com.rs` uses these helpers to read and write rule fields.
//! - Each Windows module calls [`ComApartment::new`] before touching COM.
//!
//! ## Role
//!
//! Every COM and Win32 call returns a raw status code.
//! These helpers turn those codes into owned Rust errors that keep the message Windows produced,
//! and close handles or make BSTRs into text without leaking resources.

/// What:
///     `std::marker::PhantomData` makes the COM apartment type not `Send`.
/// Why:
///     A COM apartment belongs to the thread that entered it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a marker type.
/// ```
use std::marker::PhantomData;
/// What:
///     `std::sync::atomic::{ AtomicU64, Ordering }` gives test fixture names fresh numbers.
/// Why:
///     Test fixture names must not collide with leftovers from an earlier run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: atomic number operations.
/// ```
#[cfg(test)]
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// What:
///     `CoInitializeEx` and `CoUninitialize` enter and leave a COM apartment.
/// Why:
///     Every COM call must run inside an initialise/uninitialise pair,
///     and the multithreaded apartment matches the worker threads this crate runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // COM apartment lifetime handle.
/// ```
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED,
    CoInitializeEx,
    CoUninitialize,
};

/// What:
///     `HANDLE` is an owned Win32 handle.
/// Why:
///     Handles created by Win32 calls must be closed exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI handle type.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    VARIANT_BOOL,
    VARIANT_FALSE,
    VARIANT_TRUE,
    WIN32_ERROR,
};

/// What:
///     `windows::core::{ BSTR, Error, GUID, HRESULT, Interface }` own strings and error codes.
/// Why:
///     BSTR values become text,
///     errors carry Windows messages and COM objects need interfaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI string, error and interface helpers.
/// ```
use windows::core::{
    BSTR,
    Error,
    GUID,
    HRESULT,
    Interface,
};

/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Every Windows failure keeps the operation and Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;

/// What:
///     `COUNTER` numbers unique names created in one process.
/// Why:
///     Temporary rule names and test fixtures must not collide within this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // let counter = 0;
/// ```
#[cfg(test)]
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///     `next_counter` returns a fresh number unique across processes and within this one.
/// Why:
///     Test fixture names must not collide with leftovers from an earlier test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextCounter(): number {
///   return (BigInt(process.pid) << 32n) | (counter.fetchAdd(1n) + 1n);
/// }
/// ```
#[cfg(test)]
pub(crate) fn next_counter() -> u64 {
    let count: u64 = COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    return (u64::from(std::process::id()) << 32) | (count & 0xFFFF_FFFF);
}

/// What:
///     A scope that enters a COM apartment on creation and leaves it on drop.
/// Why:
///     COM calls are only valid between `CoInitializeEx` and `CoUninitialize`,
///     so scoping the pair to a value makes the lifetime explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComApartment {
///   constructor() { this.initialized = CoInitializeEx(...).isOk(); }
///   close() { if (this.initialized) CoUninitialize(); }
/// }
/// ```
///
/// Not `Send`:
/// an apartment is owned by the thread that entered it,
/// and `CoUninitialize` must run on that same thread.
pub(crate) struct ComApartment {
    /// Whether `CoInitializeEx` succeeded and so requires `CoUninitialize`.
    initialized: bool,
    /// Keeps the type from being sent across threads.
    _not_send: PhantomData<*const ()>,
}

/// The constructor of `ComApartment`.
impl ComApartment {
    /// Associates this value with the calling thread and enters a COM apartment.
    ///
    /// # Errors
    ///
    /// Propagates the `CoInitializeEx` failure with its Windows message.
    ///
    /// # Mutates
    ///
    /// Initialises COM on the calling thread for the duration of the value.
    pub(crate) fn new() -> Result<Self, AccessError> {
        // SAFETY: CoInitializeEx takes no pointers and initialises the calling
        // thread; the flag selects the multithreaded apartment.
        let hr: HRESULT = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr.is_err() {
            return Err(hresult_error("CoInitializeEx", hr));
        }
        return Ok(Self {
            initialized: true,
            _not_send: PhantomData,
        });
    }
}

/// What:
///     `impl Drop for ComApartment` leaves the apartment on the entering thread.
/// Why:
///     `CoUninitialize` must run once for each successful `CoInitializeEx`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// close(): void { if (this.initialized) CoUninitialize(); }
/// ```
impl Drop for ComApartment {
    /// What:
    ///     `drop` leaves the COM apartment this thread entered.
    /// Why:
    ///     Leaving the apartment releases its COM resources.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { if (this.initialized) CoUninitialize(); }
    /// ```
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: this thread entered the apartment in `new`, and the value
            // is not Send, so the matching leave happens on that thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// What:
///     A COM or Win32 error with the message Windows formats for its code.
/// Why:
///     Callers need to report the failure with Windows' own wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsError(operation: string, error: Error): AccessError {
///   return new AccessError(operation, error.message, error.code);
/// }
/// ```
///
/// # Errors
///
/// Never returns `Ok`;
/// the result is always an error value.
pub(crate) fn windows_error(
    operation: &str,
    error: &Error,
) -> AccessError {
    return AccessError::with_code(operation, error.code().0, error.message());
}

/// What:
///     A Win32 status code with the message Windows formats for it.
/// Why:
///     Raw Win32 functions return integer codes rather than error objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function win32Error(operation: string, code: number): AccessError {
///   return new AccessError(operation, messageFor(code), code);
/// }
/// ```
///
/// # Errors
///
/// Never returns `Ok`;
/// the result is always an error value.
pub(crate) fn win32_error(
    operation: &str,
    code: u32,
) -> AccessError {
    let source: Error = WIN32_ERROR(code).into();
    return AccessError::with_code(operation, code as i32, source.message());
}

/// What:
///     A COM status code with the message Windows formats for it.
/// Why:
///     COM calls report errors through HRESULT rather than errno-style codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hresultError(operation: string, hr: HRESULT): AccessError {
///   return new AccessError(operation, describe(hr), hr);
/// }
/// ```
///
/// # Errors
///
/// Never returns `Ok`;
/// the result is always an error value.
fn hresult_error(
    operation: &str,
    hr: HRESULT,
) -> AccessError {
    let source: Error = Error::from_hresult(hr);
    return windows_error(operation, &source);
}

/// What:
///     A Rust `bool` from a COM `VARIANT_BOOL`.
/// Why:
///     COM booleans are `VARIANT_TRUE` (`-1`) or `VARIANT_FALSE` (`0`),
///     not 0/1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boolFromVbool(value: VARIANT_BOOL): boolean {
///   return value !== 0;
/// }
/// ```
pub(crate) fn bool_from_vbool(value: VARIANT_BOOL) -> bool {
    return value.0 != 0;
}

/// What:
///     A COM `VARIANT_BOOL` from a Rust `bool`.
/// Why:
///     COM setters expect `VARIANT_TRUE` or `VARIANT_FALSE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vbool(value: boolean): VARIANT_BOOL {
///   return value ? VARIANT_TRUE : VARIANT_FALSE;
/// }
/// ```
pub(crate) fn vbool(value: bool) -> VARIANT_BOOL {
    if value {
        return VARIANT_TRUE;
    }
    return VARIANT_FALSE;
}

/// What:
///     The text of a `BSTR`,
///     or an empty string when its pointer is null.
/// Why:
///     COM strings are length-prefixed wide strings that may be absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bstrText(value: BSTR): string {
///   return value.toString();
/// }
/// ```
pub(crate) fn bstr_text(value: &BSTR) -> String {
    return value.display().to_string();
}

/// What:
///     Closes a Win32 handle if it is not the invalid value.
/// Why:
///     Handles created by Win32 calls must be closed exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeHandle(handle: HANDLE): void {
///   if (!handle.isInvalid()) CloseHandle(handle);
/// }
/// ```
///
/// # Mutates
///
/// Closes the given handle if it is valid.
pub(crate) fn close_handle(handle: HANDLE) {
    if !handle.is_invalid() {
        // SAFETY: the handle came from a Win32 call and is not reused after
        // this close; closing an invalid handle is skipped above.
        let _closed: windows::core::Result<()> = unsafe { CloseHandle(handle) };
    }
}

/// What:
///     Creates an in-process COM object for the named class identifier.
/// Why:
///     Firewall,
///     shell and policy objects all come from `CoCreateInstance`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createInProcess<T>(classId: GUID, operation: string): Result<T> {
///   return CoCreateInstance(classId, null, CLSCTX_INPROC_SERVER);
/// }
/// ```
///
/// # Errors
///
/// Propagates the COM creation failure with its message.
pub(crate) fn create_in_process<T: Interface>(
    class_id: &GUID,
    operation: &str,
) -> Result<T, AccessError> {
    // SAFETY: CoCreateInstance allocates the object and writes it behind the
    // returned `Result` through the generated `Interface` support.
    let result: windows::core::Result<T> = unsafe {
        windows::Win32::System::Com::CoCreateInstance(
            class_id,
            None,
            windows::Win32::System::Com::CLSCTX_INPROC_SERVER,
        )
    };
    match result {
        Ok(value) => return Ok(value),
        Err(error) => return Err(windows_error(operation, &error)),
    }
}

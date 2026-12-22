//! What:
//!     Reading the company named by a file's signature when Windows says that signature is valid,
//!     for signatures inside the file and signatures stored in a catalog.
//! Why:
//!     Two versions of one program keep their rule only when both carry a valid signature naming one company.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function signatureCompany(path: string): string | undefined
//! ```

/// What:
///     `crate::catalog_tag::catalog_member_tag` spells the file hash as the uppercase hex member tag.
/// Why:
///     Catalog verification identifies the file by that tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { catalogMemberTag } from './catalog_tag.ts';
/// ```
use crate::catalog_tag::catalog_member_tag;
/// What:
///     `crate::com::windows_error` turns a Windows error into this crate's error value.
/// Why:
///     Signature verification failures that are API failures keep Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsError } from './com.ts';
/// ```
use crate::com::windows_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A missing file or a failed API call is returned,
///     not printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::string_from_wide_units` decodes UTF-16 certificate name text.
/// Why:
///     `CertGetNameStringW` returns the company name as UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `std::path::Path` is a borrowed filesystem path.
/// Why:
///     The caller names the file whose signature company is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `windows::Win32::Foundation::GENERIC_READ` names the file read access right.
/// Why:
///     Catalog verification needs read access to the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI constant.
/// ```
use windows::Win32::Foundation::GENERIC_READ;
/// What:
///     `windows::Win32::Foundation::{ HANDLE, HWND }` are the owned file handle and the null owner window.
/// Why:
///     The open file is a Win32 handle,
///     and WinVerifyTrust takes a parent window handle it ignores without UI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI handle types.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    HWND,
};
/// What:
///     `windows::Win32::Security::Cryptography::Catalog::{ CATALOG_INFO, CryptCATAdminAcquireContext, CryptCATAdminCalcHashFromFileHandle2, CryptCATAdminEnumCatalogFromHash, CryptCATAdminReleaseCatalogContext, CryptCATAdminReleaseContext, CryptCATCatalogInfoFromContext }`
///     find and verify the catalog that lists a file's hash.
/// Why:
///     Some Windows binaries carry no embedded signature and are signed only through a catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the catalog APIs.
/// ```
use windows::Win32::Security::Cryptography::Catalog::{
    CATALOG_INFO,
    CryptCATAdminAcquireContext,
    CryptCATAdminCalcHashFromFileHandle2,
    CryptCATAdminEnumCatalogFromHash,
    CryptCATAdminReleaseCatalogContext,
    CryptCATAdminReleaseContext,
    CryptCATCatalogInfoFromContext,
};
/// What:
///     `windows::Win32::Security::Cryptography::{ CertGetNameStringW, CERT_NAME_ATTR_TYPE, szOID_ORGANIZATION_NAME }`
///     read the organization attribute of the signer certificate.
/// Why:
///     The company a signature names is the certificate's `O` attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to certificate name lookup.
/// ```
use windows::Win32::Security::Cryptography::{
    CERT_NAME_ATTR_TYPE,
    CertGetNameStringW,
    szOID_ORGANIZATION_NAME,
};
/// What:
///     `windows::Win32::Security::WinTrust::{ ... }` verifies a signature and reads its signer chain.
/// Why:
///     WinVerifyTrust is the Windows answer to whether a signature is valid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows trust verification API.
/// ```
use windows::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2,
    WINTRUST_CATALOG_INFO,
    WINTRUST_DATA,
    WINTRUST_DATA_0,
    WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL,
    WTD_CHOICE_CATALOG,
    WTD_CHOICE_FILE,
    WTD_REVOCATION_CHECK_NONE,
    WTD_REVOKE_NONE,
    WTD_STATEACTION_CLOSE,
    WTD_STATEACTION_VERIFY,
    WTD_UI_NONE,
    WTD_UICONTEXT_EXECUTE,
    WTHelperGetProvSignerFromChain,
    WTHelperProvDataFromStateData,
    WinVerifyTrustEx,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, OPEN_EXISTING }`
///     open the file for catalog hashing.
/// Why:
///     The catalog hash is calculated from an open file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to file opening.
/// ```
use windows::Win32::Storage::FileSystem::{
    CreateFileW,
    FILE_ATTRIBUTE_NORMAL,
    FILE_SHARE_READ,
    OPEN_EXISTING,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the UTF-16 strings the APIs take.
/// Why:
///     File paths,
///     catalog paths and member tags cross the API as wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `Verification` is the answer of one signature check:
///     Windows said the signature is valid,
///     with its signer company if the certificate has one,
///     or Windows did not say it is valid.
///     Its sibling `Option<Option<String>>` would flatten the two levels of absence.
/// Why:
///     A valid signature without an organization still stops the catalog fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Verification = { valid: true; company?: string } | { valid: false };
/// ```
enum Verification {
    /// Windows verified the signature;
    /// the optional company is the certificate's organization.
    Valid(
        /// The certificate organization name when the signature names one.
        Option<String>,
    ),
    /// Windows did not verify the signature.
    Invalid,
}

/// What:
///     `FileHandle` closes its Win32 file handle when dropped.
/// Why:
///     Every return path after `CreateFileW` must close the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FileHandle { close(): void }
/// ```
struct FileHandle(
    /// The file handle this value closes on drop.
    HANDLE,
);

/// The close-on-drop of `FileHandle`.
impl Drop for FileHandle {
    /// What:
    ///     `drop` closes the file handle exactly once.
    /// Why:
    ///     The handle opened for catalog hashing must not leak on an error path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { CloseHandle(this.handle); }
    /// ```
    fn drop(&mut self) {
        crate::com::close_handle(self.0);
    }
}

/// What:
///     `CatalogAdmin` releases its catalog administrator context when dropped.
/// Why:
///     Every return path after acquiring the context must release it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CatalogAdmin { close(): void }
/// ```
struct CatalogAdmin(
    /// The catalog administrator context handle this value releases on drop.
    isize,
);

/// The release-on-drop of `CatalogAdmin`.
impl Drop for CatalogAdmin {
    /// What:
    ///     `drop` releases the catalog administrator context.
    /// Why:
    ///     The context must not leak on an error path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { CryptCATAdminReleaseContext(this.admin, 0); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the context came from CryptCATAdminAcquireContext and is released once here.
        let _released = unsafe { CryptCATAdminReleaseContext(self.0, 0) };
    }
}

/// What:
///     `CatalogContext` releases its catalog context and knows the administrator it came from.
/// Why:
///     The catalog context must be released with its administrator context on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CatalogContext { close(): void }
/// ```
struct CatalogContext {
    /// The administrator context the catalog context belongs to.
    admin: isize,
    /// The catalog context handle Windows returned.
    context: isize,
}

/// The release-on-drop of `CatalogContext`.
impl Drop for CatalogContext {
    /// What:
    ///     `drop` releases the catalog context with its administrator.
    /// Why:
    ///     The catalog context must not leak on an error path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { CryptCATAdminReleaseCatalogContext(this.admin, this.context, 0); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the catalog context came from CryptCATAdminEnumCatalogFromHash and is released once.
        let _released = unsafe { CryptCATAdminReleaseCatalogContext(self.admin, self.context, 0) };
    }
}

/// What:
///     `signature_company` returns the company named by the file's signature
///     when Windows says the signature is valid,
///     trying an embedded signature first and a catalog signature second.
///     It returns `None` when no valid signature exists.
///     No network request is made because revocation checks are disabled and URL retrieval is cache-only.
/// Why:
///     Update following and lookups need a signer only when Windows itself trusts the signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signatureCompany(path: string): string | undefined
/// ```
pub fn signature_company(path: &Path) -> Result<Option<String>, AccessError> {
    // `to_string_lossy` gives the wide path text the Windows APIs take; `.into_owned()` owns it.
    let path_text: String = path.to_string_lossy().into_owned();
    let wide_path: HSTRING = HSTRING::from(path_text.as_str());
    match verify_embedded(&wide_path)? {
        Verification::Valid(company) => return Ok(company),
        Verification::Invalid => {}
    }
    match verify_catalog(path, &wide_path)? {
        Verification::Valid(company) => return Ok(company),
        Verification::Invalid => return Ok(None),
    }
}

/// What:
///     `verify_embedded` asks Windows to verify the signature stored inside the file.
/// Why:
///     Most signed programs carry their signature inside the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyEmbedded(path: string): Verification
/// ```
fn verify_embedded(path_wide: &HSTRING) -> Result<Verification, AccessError> {
    // `cbStruct` carries the structure size and the other fields start zeroed.
    let mut file_info: WINTRUST_FILE_INFO = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path_wide.as_ptr()),
        ..Default::default()
    };
    // `cbStruct` carries the structure size and the other fields start zeroed.
    let mut data: WINTRUST_DATA = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &raw mut file_info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        dwUIContext: WTD_UICONTEXT_EXECUTE,
        ..Default::default()
    };
    let mut action: windows::core::GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: both structures are initialised for their full size and outlive the call.
    let status: i32 =
        unsafe { WinVerifyTrustEx(HWND(core::ptr::null_mut()), &mut action, &mut data) };
    let valid: bool = status == 0;
    let company: Option<String> = if valid {
        company_from_state(data.hWVTStateData)?
    } else {
        // `None` means no valid signature; there is no company to read.
        None
    };
    // SAFETY: WTD_STATEACTION_CLOSE releases the state every VERIFY call created.
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: the same initialised structures are passed to close the state.
    let _closed: i32 =
        unsafe { WinVerifyTrustEx(HWND(core::ptr::null_mut()), &mut action, &mut data) };
    if valid {
        return Ok(Verification::Valid(company));
    }
    return Ok(Verification::Invalid);
}

/// What:
///     `verify_catalog` finds the catalog listing the file's hash and asks Windows to verify that catalog signature.
/// Why:
///     Windows system binaries are often signed through a catalog rather than inside the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyCatalog(path: string, pathWide: string): Verification
/// ```
fn verify_catalog(
    path: &Path,
    path_wide: &HSTRING,
) -> Result<Verification, AccessError> {
    // SAFETY: read access, share read, open existing file; Windows reports failures in its own words.
    let handle: HANDLE = unsafe {
        CreateFileW(
            PCWSTR(path_wide.as_ptr()),
            GENERIC_READ.0,
            FILE_SHARE_READ,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    }
    .map_err(|error| return windows_error("CreateFileW (signature check)", &error))?;
    // `FileHandle` closes `handle` on every return path from here.
    let _file: FileHandle = FileHandle(handle);
    let metadata = std::fs::metadata(path).map_err(|error| {
        return AccessError::io("reading file metadata for signature check", &error);
    })?;
    if metadata.len() == 0 {
        return Ok(Verification::Invalid);
    }
    // `0` starts the catalog administrator context that `CryptCATAdminAcquireContext` fills.
    let mut admin: isize = 0;
    // SAFETY: no subsystem GUID and no flags selects the default catalog context.
    unsafe { CryptCATAdminAcquireContext(&mut admin, None, Some(0)) }
        .map_err(|error| return windows_error("CryptCATAdminAcquireContext", &error))?;
    // `CatalogAdmin` releases `admin` on every return path from here.
    let admin_guard: CatalogAdmin = CatalogAdmin(admin);
    let admin_handle: isize = admin_guard.0;
    // `0` starts the hash length; the first call reports how many bytes the hash needs.
    let mut hash_size: u32 = 0;
    // SAFETY: a null buffer asks only for the required size.
    unsafe {
        CryptCATAdminCalcHashFromFileHandle2(admin_handle, handle, &mut hash_size, None, Some(0))
    }
    .map_err(|error| return windows_error("CryptCATAdminCalcHashFromFileHandle2", &error))?;
    if hash_size == 0 {
        return Ok(Verification::Invalid);
    }
    // `vec![0u8; hash_size]` allocates the hash buffer the second call fills.
    let mut hash: Vec<u8> = vec![0u8; hash_size as usize];
    // SAFETY: the buffer holds `hash_size` bytes and the file handle is open.
    unsafe {
        CryptCATAdminCalcHashFromFileHandle2(
            admin_handle,
            handle,
            &mut hash_size,
            Some(hash.as_mut_ptr()),
            Some(0),
        )
    }
    .map_err(|error| return windows_error("CryptCATAdminCalcHashFromFileHandle2", &error))?;
    // `hash.truncate` drops any bytes past the length Windows actually wrote.
    hash.truncate(hash_size as usize);
    // SAFETY: the hash bytes and the open administrator context are live.
    let catalog: isize =
        unsafe { CryptCATAdminEnumCatalogFromHash(admin_handle, hash.as_slice(), None, None) };
    if catalog == 0 {
        return Ok(Verification::Invalid);
    }
    // `CatalogContext` releases `catalog` on every return path from here.
    let _catalog_guard: CatalogContext = CatalogContext {
        admin: admin_handle,
        context: catalog,
    };
    // `cbStruct` carries the structure size and the other fields start zeroed.
    let mut catalog_info: CATALOG_INFO = CATALOG_INFO {
        cbStruct: size_of::<CATALOG_INFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the catalog context is live and the info structure is initialised.
    unsafe { CryptCATCatalogInfoFromContext(catalog, &mut catalog_info, 0) }
        .map_err(|error| return windows_error("CryptCATCatalogInfoFromContext", &error))?;
    let tag: String = catalog_member_tag(hash.as_slice());
    let tag_wide: HSTRING = HSTRING::from(tag.as_str());
    // All fields are filled from the catalog binding and file hash.
    let mut trust_catalog: WINTRUST_CATALOG_INFO = WINTRUST_CATALOG_INFO {
        cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
        pcwszCatalogFilePath: PCWSTR(catalog_info.wszCatalogFile.as_ptr()),
        pcwszMemberTag: PCWSTR(tag_wide.as_ptr()),
        pcwszMemberFilePath: PCWSTR(path_wide.as_ptr()),
        hMemberFile: handle,
        pbCalculatedFileHash: hash.as_mut_ptr(),
        cbCalculatedFileHash: hash.len() as u32,
        hCatAdmin: admin_handle,
        ..Default::default()
    };
    // The fields are filled from the catalog choice and verification flags.
    let mut data: WINTRUST_DATA = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_CATALOG,
        Anonymous: WINTRUST_DATA_0 {
            pCatalog: &raw mut trust_catalog,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        dwUIContext: WTD_UICONTEXT_EXECUTE,
        ..Default::default()
    };
    let mut action: windows::core::GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: the structures are initialised and outlive the call.
    let status: i32 =
        unsafe { WinVerifyTrustEx(HWND(core::ptr::null_mut()), &mut action, &mut data) };
    let valid: bool = status == 0;
    let company: Option<String> = if valid {
        company_from_state(data.hWVTStateData)?
    } else {
        // `None` means the catalog signature is not valid; there is no company to read.
        None
    };
    // SAFETY: WTD_STATEACTION_CLOSE releases the state every VERIFY call created.
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: the same initialised structures are passed to close the state.
    let _closed: i32 =
        unsafe { WinVerifyTrustEx(HWND(core::ptr::null_mut()), &mut action, &mut data) };
    if valid {
        return Ok(Verification::Valid(company));
    }
    return Ok(Verification::Invalid);
}

/// What:
///     `company_from_state` reads the signer certificate's organization from a verification state.
/// Why:
///     The company a signature names is the organization attribute of the signer certificate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function companyFromState(state: Handle): string | undefined
/// ```
fn company_from_state(state: HANDLE) -> Result<Option<String>, AccessError> {
    // SAFETY: `state` came from a WinVerifyTrust VERIFY call and is still open.
    let provider = unsafe { WTHelperProvDataFromStateData(state) };
    if provider.is_null() {
        return Ok(None);
    }
    // SAFETY: the provider data is live until the state is closed.
    let signer = unsafe { WTHelperGetProvSignerFromChain(provider, 0, false, 0) };
    if signer.is_null() {
        return Ok(None);
    }
    // SAFETY: the signer chain pointer lives inside the provider data.
    let signer_ref = unsafe { &*signer };
    if signer_ref.csCertChain == 0 || signer_ref.pasCertChain.is_null() {
        return Ok(None);
    }
    // SAFETY: the certificate chain points at `csCertChain` entries; the first is the signer.
    let first_cert = unsafe { &*signer_ref.pasCertChain };
    let cert_context = first_cert.pCert;
    if cert_context.is_null() {
        return Ok(None);
    }
    // `pvtypepara` points at the OID text `2.5.4.10` for the organization attribute.
    let oid_pointer: *const core::ffi::c_void = szOID_ORGANIZATION_NAME.0.cast();
    // SAFETY: the certificate context is live and the OID pointer is a static string.
    let needed = unsafe {
        CertGetNameStringW(
            cert_context,
            CERT_NAME_ATTR_TYPE,
            0,
            Some(oid_pointer),
            None,
        )
    };
    if needed <= 1 {
        return Ok(None);
    }
    // `vec![0u16; needed]` allocates room for the name and its terminating zero unit.
    let mut buffer: Vec<u16> = vec![0u16; needed as usize];
    // SAFETY: the buffer has `needed` units and the certificate context is live.
    let written = unsafe {
        CertGetNameStringW(
            cert_context,
            CERT_NAME_ATTR_TYPE,
            0,
            Some(oid_pointer),
            Some(buffer.as_mut_slice()),
        )
    };
    if written == 0 {
        return Ok(None);
    }
    // `saturating_sub(1)` removes the terminating zero unit Windows counted in `written`.
    let end: usize = (written as usize).saturating_sub(1);
    let name: String = string_from_wide_units(&buffer[..end]);
    let trimmed: &str = name.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    return Ok(Some(trimmed.to_string()));
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the Windows signature controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `signature_windows_tests.rs` beside `signature_windows.rs`.
/// ```
#[cfg(test)]
#[path = "signature_windows_tests.rs"]
mod tests;

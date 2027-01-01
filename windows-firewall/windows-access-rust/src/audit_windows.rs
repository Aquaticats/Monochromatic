//! What:
//!     Reading and switching whether Windows records refused connections.
//! Why:
//!     Event 5157 appears in the Security log only while Filtering Platform Connection failures are audited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function refusedConnectionsRecorded(): boolean
//! export function setRefusedConnectionsRecorded(on: boolean): void
//! ```

/// What:
///     `crate::com::windows_error` turns a Windows error into this crate's error value.
/// Why:
///     Audit policy failures keep Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsError } from './com.ts';
/// ```
use crate::com::windows_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed audit query or change is returned with the operation and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, LUID }` are the token handle and privilege id.
/// Why:
///     Reading and changing audit policy needs the security privilege enabled on this process token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI handle and privilege types.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    LUID,
};
/// What:
///     `windows::Win32::Security::Authentication::Identity::{ AUDIT_POLICY_INFORMATION, AuditFree, AuditQuerySystemPolicy, AuditSetSystemPolicy, POLICY_AUDIT_EVENT_FAILURE, POLICY_AUDIT_EVENT_NONE, POLICY_AUDIT_EVENT_SUCCESS }`
///     read and set the connection auditing policy.
/// Why:
///     The audit setting is one system policy record for the Filtering Platform Connection subcategory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the audit policy API.
/// ```
use windows::Win32::Security::Authentication::Identity::{
    AUDIT_POLICY_INFORMATION,
    AuditFree,
    AuditQuerySystemPolicy,
    AuditSetSystemPolicy,
    POLICY_AUDIT_EVENT_FAILURE,
    POLICY_AUDIT_EVENT_NONE,
    POLICY_AUDIT_EVENT_SUCCESS,
};
/// What:
///     `windows::Win32::Security::{ AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SECURITY_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES }`
///     enable the manage-auditing-and-security-log privilege.
/// Why:
///     Windows leaves that privilege off until a program asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to token privilege adjustment.
/// ```
use windows::Win32::Security::{
    AdjustTokenPrivileges,
    LUID_AND_ATTRIBUTES,
    LookupPrivilegeValueW,
    SE_PRIVILEGE_ENABLED,
    SE_SECURITY_NAME,
    TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken }` open this process's token.
/// Why:
///     The security privilege is enabled on the token of the running process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to process token access.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};
/// What:
///     `windows::core::{ GUID, PCWSTR }` name the audit subcategory and look up the privilege.
/// Why:
///     The subcategory is identified by GUID and the privilege by its wide name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI GUID and wide-string types.
/// ```
use windows::core::{
    GUID,
    PCWSTR,
};

/// What:
///     `AUDIT_SUCCESS_BIT` is the audit-policy bit that records allowed connections.
/// Why:
///     Switching failure recording must leave the success bit unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUDIT_SUCCESS_BIT = POLICY_AUDIT_EVENT_SUCCESS;
/// ```
const AUDIT_SUCCESS_BIT: u32 = POLICY_AUDIT_EVENT_SUCCESS as u32;
/// What:
///     `AUDIT_FAILURE_BIT` is the audit-policy bit that records refused connections.
/// Why:
///     wfwc reads and switches this bit for event 5157.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUDIT_FAILURE_BIT = POLICY_AUDIT_EVENT_FAILURE;
/// ```
const AUDIT_FAILURE_BIT: u32 = POLICY_AUDIT_EVENT_FAILURE as u32;
/// What:
///     `AUDIT_NONE_BIT` is the value Windows wants when neither success nor failure is recorded.
/// Why:
///     A zero value with no bits is stored by spelling out the none constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUDIT_NONE_BIT = POLICY_AUDIT_EVENT_NONE;
/// ```
const AUDIT_NONE_BIT: u32 = POLICY_AUDIT_EVENT_NONE as u32;
/// What:
///     `CONNECTION_SUBCATEGORY` is the GUID of the "Filtering Platform Connection" audit subcategory.
/// Why:
///     Event 5157 is written by that subcategory's failure auditing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_SUBCATEGORY = "0cce9226-69ae-11d9-bed3-505054503030";
/// ```
const CONNECTION_SUBCATEGORY: GUID = GUID::from_u128(0x0cce_9226_69ae_11d9_bed3_5050_5450_3030);
/// What:
///     `OBJECT_ACCESS_CATEGORY` is the GUID of the "Object Access" audit category the subcategory belongs to.
/// Why:
///     The policy record Windows stores names both the subcategory and its category.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OBJECT_ACCESS_CATEGORY = "6997984a-797a-11d9-bed3-505054503030";
/// ```
const OBJECT_ACCESS_CATEGORY: GUID = GUID::from_u128(0x6997_984a_797a_11d9_bed3_5050_5450_3030);

/// What:
///     `enable_security_privilege` switches on the manage-auditing-and-security-log privilege for this process.
/// Why:
///     Reading and changing audit policy fails without that privilege even for an administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enableSecurityPrivilege(): void
/// ```
fn enable_security_privilege() -> Result<(), AccessError> {
    // `HANDLE::default()` starts the empty token handle `OpenProcessToken` fills.
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: opens this process's own token; closed below on every path.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) }
        .map_err(|error| return windows_error("OpenProcessToken(audit privilege)", &error))?;
    // `LUID::default()` starts the empty privilege identifier `LookupPrivilegeValueW` fills.
    let mut privilege_id: LUID = LUID::default();
    // SAFETY: the privilege name is a constant null-terminated string.
    let looked_up =
        unsafe { LookupPrivilegeValueW(PCWSTR::null(), SE_SECURITY_NAME, &mut privilege_id) };
    let wanted: TOKEN_PRIVILEGES = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: privilege_id,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    let adjusted = looked_up.and_then(|()| {
        // SAFETY: one initialised privilege entry; the previous state is not requested.
        return unsafe { AdjustTokenPrivileges(token, false, Some(&wanted), 0, None, None) };
    });
    // SAFETY: closes the token opened above exactly once on every path.
    let _closed: windows::core::Result<()> = unsafe { CloseHandle(token) };
    return adjusted.map_err(|error| return windows_error("enabling SeSecurityPrivilege", &error));
}

/// What:
///     `audit_bits` reads the current success and failure auditing bits for Filtering Platform Connection.
/// Why:
///     Both the recorded check and the setter leave the other bit as Windows had it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function auditBits(): number
/// ```
fn audit_bits() -> Result<u32, AccessError> {
    enable_security_privilege()?;
    // `null_mut` starts the record pointer AuditQuerySystemPolicy allocates for us.
    let mut found: *mut AUDIT_POLICY_INFORMATION = core::ptr::null_mut();
    // SAFETY: one subcategory GUID goes in and Windows allocates one record out.
    let ok: u8 = unsafe { AuditQuerySystemPolicy(&[CONNECTION_SUBCATEGORY], &mut found) };
    if ok == 0 || found.is_null() {
        // `from_thread` reads the Win32 error that made the query fail.
        let error = windows::core::Error::from_thread();
        return Err(windows_error(
            "AuditQuerySystemPolicy(Filtering Platform Connection)",
            &error,
        ));
    }
    // SAFETY: the call succeeded so the pointer holds one record until AuditFree.
    let setting: u32 = unsafe { (*found).AuditingInformation };
    // SAFETY: frees the allocation made by the query exactly once.
    unsafe { AuditFree(found.cast()) };
    return Ok(setting);
}

/// What:
///     `refused_connections_recorded` says whether Windows records refused connections as event 5157.
/// Why:
///     The first screen says when refusals are not recorded and names the setup command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedConnectionsRecorded(): boolean
/// ```
pub fn refused_connections_recorded() -> Result<bool, AccessError> {
    let bits: u32 = audit_bits()?;
    return Ok(bits & AUDIT_FAILURE_BIT != 0);
}

/// What:
///     `set_refused_connections_recorded` switches failure auditing for Filtering Platform Connection on or off,
///     leaving success auditing as it was.
/// Why:
///     Setup turns recording on and a test restores the previous setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setRefusedConnectionsRecorded(on: boolean): void
/// ```
pub fn set_refused_connections_recorded(on: bool) -> Result<(), AccessError> {
    // `audit_bits` enables the privilege and reads the current success and failure bits.
    let mut bits: u32 = audit_bits()? & (AUDIT_SUCCESS_BIT | AUDIT_FAILURE_BIT);
    if on {
        bits |= AUDIT_FAILURE_BIT;
    } else {
        bits &= !AUDIT_FAILURE_BIT;
    }
    if bits == 0 {
        bits = AUDIT_NONE_BIT;
    }
    let policy: AUDIT_POLICY_INFORMATION = AUDIT_POLICY_INFORMATION {
        AuditSubCategoryGuid: CONNECTION_SUBCATEGORY,
        AuditingInformation: bits,
        AuditCategoryGuid: OBJECT_ACCESS_CATEGORY,
    };
    // SAFETY: one fully initialised policy record for one subcategory.
    let ok: u8 = unsafe { AuditSetSystemPolicy(&[policy]) };
    if ok == 0 {
        // `from_thread` reads the Win32 error that made the set fail.
        let error = windows::core::Error::from_thread();
        return Err(windows_error(
            "AuditSetSystemPolicy(Filtering Platform Connection)",
            &error,
        ));
    }
    return Ok(());
}

/// What:
///     `mod tests` declares `src/audit_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls switch the real audit policy off and on behind a system-test lock and restore the original state when a test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `audit_windows_tests.rs` beside `audit_windows.rs`.
/// ```
#[cfg(test)]
#[path = "audit_windows_tests.rs"]
mod tests;

//! Whether Windows records refused connections,
//! and switching that on or off.

use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    LUID,
};
use windows::Win32::Security::Authentication::Identity::{
    AUDIT_POLICY_INFORMATION,
    AuditFree,
    AuditQuerySystemPolicy,
    AuditSetSystemPolicy,
    POLICY_AUDIT_EVENT_FAILURE,
    POLICY_AUDIT_EVENT_NONE,
    POLICY_AUDIT_EVENT_SUCCESS,
};
use windows::Win32::Security::{
    AdjustTokenPrivileges,
    LUID_AND_ATTRIBUTES,
    LookupPrivilegeValueW,
    SE_PRIVILEGE_ENABLED,
    SE_SECURITY_NAME,
    TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};
use windows::core::{
    GUID,
    PCWSTR,
};

use crate::error::{
    Result,
    WfwcError,
};

/// Audit flag bits,
/// in the type the policy record stores.
const SUCCESS: u32 = POLICY_AUDIT_EVENT_SUCCESS as u32;
/// The failure bit.
const FAILURE: u32 = POLICY_AUDIT_EVENT_FAILURE as u32;
/// "Record nothing",
/// which Windows wants spelled out.
const NONE: u32 = POLICY_AUDIT_EVENT_NONE as u32;

/// "Filtering Platform Connection",
/// whose failure events name the program that was refused.
const CONNECTION: GUID = GUID::from_u128(0x0cce_9226_69ae_11d9_bed3_5050_5450_3030);
/// The "Object Access" category the subcategory belongs to.
const OBJECT_ACCESS: GUID = GUID::from_u128(0x6997_984a_797a_11d9_bed3_5050_5450_3030);

/// Switch on the "manage auditing and security log" privilege,
/// which administrators hold but Windows leaves switched off until a program asks.
fn enable_security_privilege() -> Result<()> {
    let failed = |step: &str, error: windows::core::Error| {
        return WfwcError::Invalid(format!(
            "cannot use the security privilege ({step}): {}",
            error.message()
        ));
    };
    let mut token = HANDLE::default();
    // SAFETY: opens this process's own token; closed below.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) }
        .map_err(|e| return failed("opening the process token", e))?;
    let mut id = LUID::default();
    // SAFETY: the privilege name is a constant null terminated string.
    let looked_up = unsafe { LookupPrivilegeValueW(PCWSTR::null(), SE_SECURITY_NAME, &mut id) };
    let wanted = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: id,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    // SAFETY: one initialised entry; the previous state is not asked for.
    let adjusted = looked_up.and_then(|()| unsafe {
        return AdjustTokenPrivileges(token, false, Some(&wanted), 0, None, None);
    });
    // SAFETY: closes the token opened above, once. A failed close needs no action.
    let _closed = unsafe { CloseHandle(token) };
    return adjusted.map_err(|e| return failed("switching it on", e));
}

/// The current audit setting for connections,
/// as Windows' bit flags.
fn current() -> Result<u32> {
    enable_security_privilege()?;
    let mut found: *mut AUDIT_POLICY_INFORMATION = std::ptr::null_mut();
    // SAFETY: one GUID goes in; Windows allocates one record, freed below.
    let ok = unsafe { AuditQuerySystemPolicy(&[CONNECTION], &mut found) };
    if ok == 0 || found.is_null() {
        return Err(WfwcError::Invalid(
            "cannot read whether refused connections are recorded\nhint: run as administrator"
                .to_string(),
        ));
    }
    // SAFETY: the call succeeded, so the pointer holds one record until AuditFree.
    let setting = unsafe { (*found).AuditingInformation };
    // SAFETY: frees the allocation made by the query, once.
    unsafe { AuditFree(found.cast()) };
    return Ok(setting);
}

/// Whether refused connections are being recorded.
pub fn records_blocked() -> Result<bool> {
    return Ok(current()? & FAILURE != 0);
}

/// Start or stop recording refused connections,
/// leaving the recording of allowed ones as it was.
pub fn set_records_blocked(on: bool) -> Result<()> {
    let mut setting = current()? & (SUCCESS | FAILURE);
    if on {
        setting |= FAILURE;
    } else {
        setting &= !FAILURE;
    }
    if setting == 0 {
        setting = NONE;
    }
    let policy = AUDIT_POLICY_INFORMATION {
        AuditSubCategoryGuid: CONNECTION,
        AuditingInformation: setting,
        AuditCategoryGuid: OBJECT_ACCESS,
    };
    // SAFETY: one fully initialised record.
    if unsafe { AuditSetSystemPolicy(&[policy]) } == 0 {
        return Err(WfwcError::NotElevated("changing what Windows records"));
    }
    return Ok(());
}

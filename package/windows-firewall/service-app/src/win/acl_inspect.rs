//! What:
//!     Reading one path's DACL and comparing its access entries against the allowed account list.
//! Why:
//!     The data folder,
//!     state file and program folder checks share one descriptor reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inspectDacl(path: string): DaclReport
//! ```

/// What:
///     `std::path::Path` borrows the path whose DACL is read.
/// Why:
///     The checks read a folder or file path without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `crate::win::acl::WRITE_MASK` names every access right that grants writing.
/// Why:
///     The report treats an allow entry with one of these rights as a foreign writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WRITE_MASK } from './acl';
/// ```
use crate::win::acl::WRITE_MASK;
/// What:
///     `windows::Win32::Foundation::{ ERROR_SUCCESS, HLOCAL, LocalFree }` carry the error value and free the SIDs.
/// Why:
///     The descriptor and each SID allocation must be released after reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error and memory helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSidToSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT }`
///     convert the allowed SID text and read a path's DACL.
/// Why:
///     Comparing ACE SIDs needs parsed allowed SIDs and the path's descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ACL and SID calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSidToSidW,
    GetNamedSecurityInfoW,
    SE_FILE_OBJECT,
};
/// What:
///     `windows::Win32::Security::SECURITY_DESCRIPTOR_CONTROL` holds the descriptor control word.
/// Why:
///     The protected bit is read from that control word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 descriptor control bits.
/// ```
use windows::Win32::Security::SECURITY_DESCRIPTOR_CONTROL;
/// What:
///     `windows::Win32::Security::{ ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl, PSECURITY_DESCRIPTOR, PSID, SE_DACL_PROTECTED }`
///     walk a DACL's entries and compare each containing SID.
/// Why:
///     The report names whether the DACL is protected and which foreign accounts hold allow entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ACL and SID calls.
/// ```
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE,
    ACL,
    ACL_SIZE_INFORMATION,
    AclSizeInformation,
    DACL_SECURITY_INFORMATION,
    EqualSid,
    GetAce,
    GetAclInformation,
    GetSecurityDescriptorControl,
    PSECURITY_DESCRIPTOR,
    PSID,
    SE_DACL_PROTECTED,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     The ACL calls take wide paths and SID text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `ALLOWED_SID_TEXTS` names the accounts whose ACEs are allowed on the data and program folders.
/// Why:
///     Windows puts TrustedInstaller,
///     creator owner and package-read ACEs on Program Files,
///     while only SYSTEM,
///     Administrators,
///     TrustedInstaller and read-only built-ins may appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOWED_SID_TEXTS = ["S-1-5-18", "S-1-5-32-544", "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464", "S-1-3-0", "S-1-5-32-545", "S-1-15-2-1", "S-1-15-2-2", "S-1-5-11"];
/// ```
const ALLOWED_SID_TEXTS: [&str; 8] = [
    "S-1-5-18",
    "S-1-5-32-544",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
    "S-1-3-0",
    "S-1-5-32-545",
    "S-1-15-2-1",
    "S-1-15-2-2",
    "S-1-5-11",
];

/// What:
///     `allowed_sids` converts the allowed SID texts into native SID pointers.
/// Why:
///     Each ACE SID is compared against these pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedSids(): PSID[]
/// ```
fn allowed_sids() -> Result<Vec<PSID>, String> {
    let mut sids: Vec<PSID> = Vec::new();
    for text in ALLOWED_SID_TEXTS {
        let wide: HSTRING = HSTRING::from(text);
        let mut sid: PSID = PSID::default();
        // SAFETY: the SID text outlives the call and the returned SID is freed by the caller.
        if let Err(error) = unsafe { ConvertStringSidToSidW(PCWSTR(wide.as_ptr()), &mut sid) } {
            free_sids(sids);
            return Err(format!("cannot parse the allowed SID {text}: {error}"));
        }
        sids.push(sid);
    }
    return Ok(sids);
}
/// What:
///     `free_sids` releases every native SID returned by `allowed_sids`.
/// Why:
///     Each `ConvertStringSidToSidW` result is an allocation that must be freed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freeSids(sids: PSID[]): void
/// ```
fn free_sids(sids: Vec<PSID>) {
    for sid in sids {
        // SAFETY: the SID came from ConvertStringSidToSidW and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sid.0)));
        }
    }
}
/// What:
///     `read_dacl` reads one path's DACL and returns its protected flag and ACE summary.
/// Why:
///     Both the data-folder check and the program-folder check inspect the same descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDacl(path: string): { protected: boolean; unsafeAce: boolean; allowedAces: number }
/// ```
pub(super) struct DaclReport {
    /// Whether the DACL blocks inheritance from the parent.
    pub(super) protected: bool,
    /// Whether an allow ACE gives write access to anyone outside SYSTEM and Administrators.
    pub(super) foreign_writer: bool,
    /// Whether an allow ACE names anyone outside SYSTEM and Administrators.
    pub(super) foreign_allow: bool,
    /// Count of allow ACEs.
    pub(super) allowed_count: u32,
}
/// What:
///     `inspect_dacl` reads one path's DACL and reports its protected flag and entries.
/// Why:
///     The checks compare ACE SIDs and write masks without changing the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectDacl(path: string): DaclReport
/// ```
pub(super) fn inspect_dacl(path: &Path) -> Result<DaclReport, String> {
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    // SAFETY: the wide path outlives the call and the descriptor is freed below.
    let status = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl),
            None,
            &mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot read the ACL of {}: Windows error {}",
            path.display(),
            status.0
        ));
    }
    let mut control_raw: u16 = 0;
    let mut revision: u32 = 0;
    // SAFETY: the descriptor is valid while the control word is read.
    let control_ok =
        unsafe { GetSecurityDescriptorControl(descriptor, &mut control_raw, &mut revision) }
            .is_ok();
    let protected: bool =
        control_ok && (SECURITY_DESCRIPTOR_CONTROL(control_raw).0 & SE_DACL_PROTECTED.0) != 0;
    let allowed: Vec<PSID> = match allowed_sids() {
        Ok(allowed) => allowed,
        Err(error) => {
            // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(descriptor.0)));
            }
            return Err(error);
        }
    };
    let mut report: DaclReport = DaclReport {
        protected,
        foreign_writer: false,
        foreign_allow: false,
        allowed_count: 0,
    };
    if dacl.is_null() {
        free_sids(allowed);
        // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err(format!("{} has no DACL", path.display()));
    }
    let mut info: ACL_SIZE_INFORMATION = ACL_SIZE_INFORMATION::default();
    // SAFETY: one valid ACL and a correctly sized info record.
    let info_ok = unsafe {
        GetAclInformation(
            dacl,
            (&raw mut info).cast(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    };
    if info_ok.is_ok() {
        for index in 0..info.AceCount {
            let mut ace_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
            // SAFETY: the index is below AceCount and the pointer receives one ACE.
            if unsafe { GetAce(dacl, index, &mut ace_ptr) }.is_err() {
                continue;
            }
            let ace: *const ACCESS_ALLOWED_ACE = ace_ptr.cast();
            // SAFETY: the ACE pointer is valid for this iteration.
            let header_type: u8 = unsafe { (*ace).Header.AceType };
            if header_type != 0 {
                continue;
            }
            report.allowed_count = report.allowed_count.saturating_add(1);
            // SAFETY: the ACE type is allow and its SID starts at SidStart.
            let mask: u32 = unsafe { (*ace).Mask };
            // SAFETY: the allow ACE pointer is valid for this iteration.
            let sid: PSID = unsafe { PSID((&raw const (*ace).SidStart) as *mut std::ffi::c_void) };
            let allowed_owner: bool = allowed.iter().any(|known| {
                // SAFETY: both SIDs point at valid SID memory for the comparison.
                return unsafe { EqualSid(sid, *known) }.is_ok();
            });
            if !allowed_owner {
                report.foreign_allow = true;
                if (mask & WRITE_MASK) != 0 {
                    report.foreign_writer = true;
                }
            }
        }
    }
    free_sids(allowed);
    // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    return Ok(report);
}

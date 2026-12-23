//! What:
//!     Reading one path's owner and DACL and judging every access entry.
//! Why:
//!     Only the system account,
//!     administrators and TrustedInstaller may write the program folder,
//!     ordinary users may read it,
//!     and nothing but the system account and administrators may touch the data folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inspectDacl(path: string): DaclReport
//! ```

/// What:
///     `std::path::Path` borrows the path whose owner and DACL are read.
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
///     The report treats an allow entry with one of these rights as a write entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WRITE_MASK } from './acl';
/// ```
use crate::win::acl::{
    ANCESTOR_REPLACE_MASK,
    REPLACE_MASK,
    WRITE_MASK,
};
/// What:
///     `windows::Win32::Foundation::{ ERROR_SUCCESS, HLOCAL, LocalFree }` carry the error value and free allocations.
/// Why:
///     The descriptor and each SID allocation are released after reading.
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
///     convert SID text and read a path's owner and DACL.
/// Why:
///     Comparing SIDs needs parsed allowed SIDs and the path's descriptor.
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
///     `windows::Win32::Security::{ ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SE_DACL_PROTECTED }`
///     walk a DACL's entries and compare each SID.
/// Why:
///     The report names the owner class,
///     protected state and every foreign write or allow entry.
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
    OWNER_SECURITY_INFORMATION,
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
///     `PRIVILEGED_WRITE_SID_TEXTS` names the only accounts that may write the program folder or data folder.
/// Why:
///     SYSTEM,
///     Administrators and TrustedInstaller are the only principals no ordinary user controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVILEGED_WRITE_SID_TEXTS = ["S-1-5-18", "S-1-5-32-544", "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464"];
/// ```
const PRIVILEGED_WRITE_SID_TEXTS: [&str; 3] = [
    "S-1-5-18",
    "S-1-5-32-544",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];
/// What:
///     `PROGRAM_READER_SID_TEXTS` names read-only accounts allowed on the program folder.
/// Why:
///     Users,
///     authenticated users,
///     creator owner (inherit-only) and app packages may read programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_READER_SID_TEXTS = ["S-1-3-0", "S-1-5-32-545", "S-1-15-2-1", "S-1-15-2-2", "S-1-5-11"];
/// ```
const PROGRAM_READER_SID_TEXTS: [&str; 5] = [
    "S-1-3-0",
    "S-1-5-32-545",
    "S-1-15-2-1",
    "S-1-15-2-2",
    "S-1-5-11",
];
/// What:
///     `CREATOR_OWNER_SID_TEXT` is the creator-owner SID.
/// Why:
///     Creator owner may appear only as an inherit-only entry on a program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATOR_OWNER_SID_TEXT = "S-1-3-0";
/// ```
const CREATOR_OWNER_SID_TEXT: &str = "S-1-3-0";
/// What:
///     `INHERIT_ONLY_ACE_FLAG` is the ACE flag bit for entries that apply only to children.
/// Why:
///     Creator owner is allowed only when inherit-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INHERIT_ONLY_ACE_FLAG = 0x08;
/// ```
const INHERIT_ONLY_ACE_FLAG: u8 = 0x08;

/// What:
///     `DaclReport` is what one path's owner and DACL allow.
/// Why:
///     The data folder,
///     program folder,
///     program file and parent checks all judge one report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DaclReport = { protected: boolean; owner_trusted: boolean; foreign_writer: boolean; foreign_replacer: boolean; foreign_allow: boolean; non_admin_allow: boolean; allowed_count: number; ancestor_foreign_replacer: boolean; program_foreign_writer: boolean; foreign_unknown_ace: boolean };
/// ```
pub(super) struct DaclReport {
    /// Whether the DACL blocks inheritance from the parent.
    pub(super) protected: bool,
    /// Whether the owner is SYSTEM,
    /// Administrators or TrustedInstaller.
    pub(super) owner_trusted: bool,
    /// Whether a write allow entry names an account other than the privileged writers.
    pub(super) foreign_writer: bool,
    /// Whether an account outside the privileged writers may delete or re-permission the path.
    pub(super) foreign_replacer: bool,
    /// Whether an allow entry names an account not allowed on the program folder,
    /// or an unknown ACE type appears.
    pub(super) foreign_allow: bool,
    /// Whether an allow entry names anyone other than SYSTEM,
    /// Administrators or TrustedInstaller.
    pub(super) non_admin_allow: bool,
    /// Count of plain allow ACEs.
    pub(super) allowed_count: u32,
    /// Whether a non-privileged direct allow entry may rename,
    /// delete or re-permission an ancestor folder,
    /// or delete what is inside it.
    pub(super) ancestor_foreign_replacer: bool,
    /// Whether a non-privileged allow entry may write,
    /// replace,
    /// delete children or be inherited with writing on the program folder or file.
    pub(super) program_foreign_writer: bool,
    /// Whether a DACL entry has a kind this code does not know.
    pub(super) foreign_unknown_ace: bool,
}

/// What:
///     `parse_sids` converts a list of SID texts into native SID pointers.
/// Why:
///     Each ACE SID is compared against these pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSids(texts: string[]): PSID[]
/// ```
fn parse_sids(texts: &[&str]) -> Result<Vec<PSID>, String> {
    let mut sids: Vec<PSID> = Vec::new();
    for text in texts {
        let wide: HSTRING = HSTRING::from(*text);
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
///     `free_sids` releases every parsed SID once.
/// Why:
///     Each `ConvertStringSidToSidW` result is an allocation.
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
///     `equals_any` says whether one SID equals any SID in a list.
/// Why:
///     Owner and ACE checks compare SIDs against the allowed lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function equalsAny(sid: PSID, known: PSID[]): boolean
/// ```
fn equals_any(
    sid: PSID,
    known: &[PSID],
) -> bool {
    for entry in known {
        // SAFETY: both SIDs point at valid SID memory for the comparison.
        if unsafe { EqualSid(sid, *entry) }.is_ok() {
            return true;
        }
    }
    return false;
}

/// What:
///     `inspect_dacl` reads one path's owner and DACL and reports its trust facts.
/// Why:
///     The checks compare owner,
///     ACE SIDs,
///     masks and ACE kinds without changing the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectDacl(path: string): DaclReport
/// ```
pub(super) fn inspect_dacl(path: &Path) -> Result<DaclReport, String> {
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut owner: PSID = PSID::default();
    // SAFETY: the wide path outlives the call and the descriptor is freed below.
    let status = unsafe {
        GetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION | OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            Some(&mut dacl),
            None,
            &mut descriptor,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot read the owner and ACL of {}: Windows error {}",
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
    let privileged: Vec<PSID> = match parse_sids(&PRIVILEGED_WRITE_SID_TEXTS) {
        Ok(sids) => sids,
        Err(error) => {
            // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(descriptor.0)));
            }
            return Err(error);
        }
    };
    let readers: Vec<PSID> = match parse_sids(&PROGRAM_READER_SID_TEXTS) {
        Ok(sids) => sids,
        Err(error) => {
            free_sids(privileged);
            // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(descriptor.0)));
            }
            return Err(error);
        }
    };
    let creator_owner: Vec<PSID> = match parse_sids(&[CREATOR_OWNER_SID_TEXT]) {
        Ok(sids) => sids,
        Err(error) => {
            free_sids(privileged);
            free_sids(readers);
            // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(descriptor.0)));
            }
            return Err(error);
        }
    };
    let owner_trusted: bool = !owner.0.is_null() && equals_any(owner, privileged.as_slice());
    let mut report: DaclReport = DaclReport {
        protected,
        owner_trusted,
        foreign_writer: false,
        foreign_replacer: false,
        foreign_allow: false,
        non_admin_allow: false,
        allowed_count: 0,
        ancestor_foreign_replacer: false,
        program_foreign_writer: false,
        foreign_unknown_ace: false,
    };
    if dacl.is_null() {
        free_sids(privileged);
        free_sids(readers);
        free_sids(creator_owner);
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
            // SAFETY: the ACE pointer is valid for this iteration.
            let ace_flags: u8 = unsafe { (*ace).Header.AceFlags };
            if header_type != 0 {
                // Known deny ACEs do not grant access; any other kind is not trusted.
                if header_type != 1 {
                    report.foreign_unknown_ace = true;
                    report.foreign_allow = true;
                }
                continue;
            }
            report.allowed_count = report.allowed_count.saturating_add(1);
            // SAFETY: the ACE type is allow and its SID starts at SidStart.
            let mask: u32 = unsafe { (*ace).Mask };
            // SAFETY: the allow ACE pointer is valid for this iteration.
            let sid: PSID = unsafe { PSID((&raw const (*ace).SidStart) as *mut std::ffi::c_void) };
            let is_privileged: bool = equals_any(sid, privileged.as_slice());
            let is_creator_owner: bool = equals_any(sid, creator_owner.as_slice());
            let is_reader: bool = equals_any(sid, readers.as_slice());
            if !is_privileged {
                report.non_admin_allow = true;
            }
            if (mask & WRITE_MASK) != 0
                && !is_privileged
                && !(is_creator_owner && (ace_flags & INHERIT_ONLY_ACE_FLAG) != 0)
            {
                report.foreign_writer = true;
            }
            if (mask & REPLACE_MASK) != 0
                && !is_privileged
                && !(is_creator_owner && (ace_flags & INHERIT_ONLY_ACE_FLAG) != 0)
            {
                report.foreign_replacer = true;
            }
            if !is_privileged {
                if is_creator_owner {
                    if (ace_flags & INHERIT_ONLY_ACE_FLAG) == 0 {
                        report.foreign_allow = true;
                    }
                } else if !is_reader {
                    report.foreign_allow = true;
                }
                if (mask & WRITE_MASK) != 0
                    && !(is_creator_owner && (ace_flags & INHERIT_ONLY_ACE_FLAG) != 0)
                {
                    report.program_foreign_writer = true;
                }
                if (ace_flags & INHERIT_ONLY_ACE_FLAG) == 0
                    && (mask & ANCESTOR_REPLACE_MASK) != 0
                {
                    report.ancestor_foreign_replacer = true;
                }
            }
        }
    }
    free_sids(privileged);
    free_sids(readers);
    free_sids(creator_owner);
    // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    return Ok(report);
}

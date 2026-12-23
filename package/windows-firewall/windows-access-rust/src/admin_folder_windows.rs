//! What:
//!     Deciding whether one folder on Windows can be changed only by the system account,
//!     administrators or TrustedInstaller.
//! Why:
//!     The raised removal reads the service state from ProgramData,
//!     and an ordinary user may own a folder there that only looks like the service's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pathIsAdminOnlyFolder(path: string): boolean
//! ```

/// What:
///     `MetadataExt` exposes the Windows file attributes that mark a link or junction.
/// Why:
///     A link or junction at the folder path must never count as a trusted folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.lstatSync(...).isSymbolicLink().
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `Path` borrows the folder path whose owner and permissions are checked.
/// Why:
///     The check reads metadata and a security descriptor without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `AccessError` is this crate's one error value for Windows failures.
/// Why:
///     Callers see why the folder could not be inspected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error';
/// ```
use crate::error::AccessError;
/// What:
///     `ERROR_SUCCESS, HLOCAL, LocalFree` carry the registry-style success code and free native allocations.
/// Why:
///     The security descriptor and every parsed SID are allocations released after inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 status and memory helpers.
/// ```
use windows::Win32::Foundation::{
    ERROR_SUCCESS,
    HLOCAL,
    LocalFree,
};
/// What:
///     `ConvertStringSidToSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT` read a path's owner and DACL and parse SID text.
/// Why:
///     The check compares the owner and every allow entry with the trusted accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor and SID calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSidToSidW,
    GetNamedSecurityInfoW,
    SE_FILE_OBJECT,
};
/// What:
///     `ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetSecurityDescriptorControl, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SE_DACL_PROTECTED`
///     walk the DACL and compare account identifiers.
/// Why:
///     A folder is trusted only when its DACL is protected,
///     its owner is trusted and every allow entry names only trusted accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 DACL and SID calls.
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
///     `HSTRING, PCWSTR` own and lend the UTF-16 path and SID text given to Windows.
/// Why:
///     Every security call takes wide strings.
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
///     `TRUSTED_SID_TEXTS` names the only accounts no ordinary user controls.
/// Why:
///     SYSTEM,
///     Administrators and TrustedInstaller are the accounts allowed on a trusted shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUSTED_SID_TEXTS = ['S-1-5-18', 'S-1-5-32-544', 'S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'];
/// ```
const TRUSTED_SID_TEXTS: [&str; 3] = [
    "S-1-5-18",
    "S-1-5-32-544",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];
/// What:
///     `FILE_ATTRIBUTE_REPARSE_POINT` is the attribute bit Windows sets on links and junctions.
/// Why:
///     A link or junction could point at a folder the caller did not mean to trust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
/// ```
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
/// What:
///     `ACE_TYPE_ALLOW` is the ACE type value for an allow entry.
/// Why:
///     Only allow entries grant access and their account identifiers are checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACE_TYPE_ALLOW = 0;
/// ```
const ACE_TYPE_ALLOW: u8 = 0;
/// What:
///     `ACE_TYPE_DENY` is the ACE type value for a deny entry.
/// Why:
///     A known deny entry grants nothing and is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACE_TYPE_DENY = 1;
/// ```
const ACE_TYPE_DENY: u8 = 1;

/// What:
///     `parse_sids` converts trusted account SID texts into native SID pointers.
/// Why:
///     Owner and allow entries are compared with these pointers through `EqualSid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSids(): PSID[]
/// ```
fn parse_sids() -> Result<Vec<PSID>, AccessError> {
    // `Vec::new()` starts the SID list empty.
    let mut sids: Vec<PSID> = Vec::new();
    for text in TRUSTED_SID_TEXTS {
        let wide: HSTRING = HSTRING::from(text);
        let mut sid: PSID = PSID::default();
        // SAFETY: the SID text outlives the call and the returned SID is freed by the caller.
        if let Err(error) = unsafe { ConvertStringSidToSidW(PCWSTR(wide.as_ptr()), &mut sid) } {
            free_sids(sids);
            return Err(AccessError::with_code(
                "ConvertStringSidToSidW",
                error.code().0,
                format!(
                    "cannot parse the trusted account {text}: {}",
                    error.message()
                ),
            ));
        }
        sids.push(sid);
    }
    return Ok(sids);
}

/// What:
///     `free_sids` releases every parsed SID once.
/// Why:
///     Each `ConvertStringSidToSidW` result owns an allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freeSids(sids: PSID[]): void
/// ```
fn free_sids(sids: Vec<PSID>) {
    for sid in sids {
        // SAFETY: each SID came from ConvertStringSidToSidW and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sid.0)));
        }
    }
}

/// What:
///     `sid_matches_any` says whether one SID equals any trusted SID.
/// Why:
///     The owner and every allow entry use the same account comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidMatchesAny(sid: PSID, trusted: PSID[]): boolean
/// ```
fn sid_matches_any(
    sid: PSID,
    trusted: &[PSID],
) -> bool {
    for known in trusted {
        // SAFETY: both pointers name valid SIDs while the descriptor lives.
        if unsafe { EqualSid(sid, *known) }.is_ok() {
            return true;
        }
    }
    return false;
}

/// What:
///     `path_is_admin_only_folder` says whether only trusted accounts can change a folder.
/// Why:
///     Raised removal reads its state file only when the folder that holds it belongs to wfwc and not to an ordinary user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathIsAdminOnlyFolder(path: string): Result<boolean, AccessError>
/// ```
pub fn path_is_admin_only_folder(path: &Path) -> Result<bool, AccessError> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(AccessError::io("inspecting a folder", &error)),
    };
    if !metadata.is_dir() || (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
        return Ok(false);
    }
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut owner: PSID = PSID::default();
    // SAFETY: the wide path outlives the call and the returned descriptor is freed below.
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
        return Err(AccessError::with_code(
            "GetNamedSecurityInfoW",
            status.0 as i32,
            format!(
                "cannot read the owner and permissions of {}: Windows error {}",
                path.display(),
                status.0
            ),
        ));
    }
    let trusted: Vec<PSID> = match parse_sids() {
        Ok(sids) => sids,
        Err(error) => {
            // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
            unsafe {
                let _ = LocalFree(Some(HLOCAL(descriptor.0)));
            }
            return Err(error);
        }
    };
    let mut control_raw: u16 = 0;
    let mut revision: u32 = 0;
    // SAFETY: the descriptor is valid while its control word is read.
    let control_ok =
        unsafe { GetSecurityDescriptorControl(descriptor, &mut control_raw, &mut revision) }
            .is_ok();
    let protected: bool = control_ok
        && (windows::Win32::Security::SECURITY_DESCRIPTOR_CONTROL(control_raw).0
            & SE_DACL_PROTECTED.0)
            != 0;
    let owner_trusted: bool = !owner.0.is_null() && sid_matches_any(owner, trusted.as_slice());
    let mut allowed_count: u32 = 0;
    let mut trusted_only: bool = true;
    if dacl.is_null() {
        trusted_only = false;
    } else {
        let mut info: ACL_SIZE_INFORMATION = ACL_SIZE_INFORMATION::default();
        // SAFETY: one valid ACL and a correctly sized information buffer.
        let info_ok = unsafe {
            GetAclInformation(
                dacl,
                (&raw mut info).cast(),
                std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
                AclSizeInformation,
            )
        };
        if info_ok.is_err() {
            trusted_only = false;
        } else {
            for index in 0..info.AceCount {
                let mut ace_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
                // SAFETY: the index is below AceCount and the pointer receives one ACE.
                if unsafe { GetAce(dacl, index, &mut ace_ptr) }.is_err() {
                    trusted_only = false;
                    continue;
                }
                let ace: *const ACCESS_ALLOWED_ACE = ace_ptr.cast();
                // SAFETY: the ACE pointer is valid for this iteration.
                let ace_type: u8 = unsafe { (*ace).Header.AceType };
                if ace_type == ACE_TYPE_DENY {
                    continue;
                }
                if ace_type != ACE_TYPE_ALLOW {
                    trusted_only = false;
                    continue;
                }
                allowed_count = allowed_count.saturating_add(1);
                // SAFETY: the allow ACE stores its account SID right after the header and mask.
                let sid: PSID =
                    unsafe { PSID((&raw const (*ace).SidStart) as *mut std::ffi::c_void) };
                if !sid_matches_any(sid, trusted.as_slice()) {
                    trusted_only = false;
                }
            }
        }
    }
    free_sids(trusted);
    // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    return Ok(protected && owner_trusted && trusted_only && allowed_count > 0);
}

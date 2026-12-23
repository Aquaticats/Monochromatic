//! What:
//!     Reading one Windows path's owner and access entries,
//!     and deciding from them who may change the folder.
//! Why:
//!     The service and the commands trust a folder only through this one Windows read and one shared judgement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inspectDacl(path: string): FolderRights;
//! export function inspectFolderState(path: string): FolderState;
//! export function pathIsAdminOnlyFolder(path: string): boolean;
//! ```

/// What:
///     `AccessError` is this crate's one failure value for Windows calls.
/// Why:
///     Callers see which security read failed and Windows' own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error';
/// ```
use crate::error::AccessError;
/// What:
///     `FolderRights` is the shared judged report of one path's owner and entries.
/// Why:
///     Service and command callers read the same reported facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderRights } from './folder_rights';
/// ```
use crate::folder_rights::{
    ACE_TYPE_ALLOW,
    AccessEntry,
    FolderRights,
    PROGRAM_READER_SIDS,
    classify_folder_rights,
    folder_is_admin_only_writable,
};
/// What:
///     `MetadataExt` reads the Windows file attributes that mark links and junctions.
/// Why:
///     A link at a folder path must never count as a trusted folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.lstatSync(...).isSymbolicLink().
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `Path` borrows the path whose owner and entries are read.
/// Why:
///     The checks read a file or folder path without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `folder_permission_text` holds the sentences a person reads on these failures.
/// Why:
///     Every person-read message stands in rule core with its accepted testdata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as text from 'wfwc-rule-core/folder_permission_text';
/// ```
use wfwc_rule_core::folder_permission_text as text;
/// What:
///     `ERROR_SUCCESS, HLOCAL, LocalFree` carry the success code and free native allocations.
/// Why:
///     The descriptor and every text SID are allocations released after reading.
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
///     `ConvertSidToStringSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT` read a path's owner and DACL and print SIDs.
/// Why:
///     The shared Linux decision compares account SIDs as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor and SID calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertSidToStringSidW,
    GetNamedSecurityInfoW,
    SE_FILE_OBJECT,
};
/// What:
///     `ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION, GetAce, GetAclInformation, GetSecurityDescriptorControl, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SECURITY_DESCRIPTOR_CONTROL, SE_DACL_PROTECTED`
///     walk the DACL and read its protected bit.
/// Why:
///     The shared report needs every entry's kind,
///     flags,
///     mask and account text,
///     and the protected bit.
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
    GetAce,
    GetAclInformation,
    GetSecurityDescriptorControl,
    OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    PSID,
    SE_DACL_PROTECTED,
    SECURITY_DESCRIPTOR_CONTROL,
};
/// What:
///     `HSTRING, PCWSTR, PWSTR` own,
///     lend and receive UTF-16 strings at the Win32 boundary.
/// Why:
///     Every security call takes or returns wide text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};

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
///     `FolderState` is what one path looks like before its rights are judged:
///     missing,
///     not a folder,
///     a link or junction,
///     or an ordinary folder with its judged rights.
///     Its sibling is `bool`,
///     which could not keep a link apart from a missing path for error messages.
/// Why:
///     The data folder check and removal need to tell these cases apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderState = { kind: 'missing' } | { kind: 'not_folder' } | { kind: 'link' } | { kind: 'directory'; rights: FolderRights };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FolderState {
    /// No path exists at this place.
    Missing,
    /// A file or other entry that is not a folder exists here.
    NotFolder,
    /// A link or junction exists here.
    Link,
    /// An ordinary folder exists here with its judged owner and rights.
    Directory(
        /// The judged owner and access entries of this folder.
        FolderRights,
    ),
}

/// What:
///     `sid_to_text` asks Windows for the `S-1-...` text of one account SID.
/// Why:
///     The Linux-tested decision compares account texts instead of native SID pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidToText(sid: PSID, pathText: string): string
/// ```
fn sid_to_text(
    sid: PSID,
    path_text: &str,
) -> Result<String, AccessError> {
    // What: Hold the pointer Windows writes for the text SID.
    // Why: ConvertSidToStringSidW allocates the string behind this pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let raw: PWSTR = PWSTR.null();
    // ```
    let mut raw: PWSTR = PWSTR::null();
    // SAFETY: the SID lives while this call runs and the pointer receives one allocated string.
    let converted = unsafe { ConvertSidToStringSidW(sid, &mut raw) };
    // What: Return a failure with the path and Windows' message when conversion fails.
    // Why: An unreadable account identifier must fail closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (converted.isErr()) return fail(pathText, converted.error);
    // ```
    if let Err(error) = converted {
        // What: Build the error detail text once.
        // Why: The rule-core sentence needs the Windows message as a borrowed string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail: string = String(error);
        // ```
        let detail: String = format!("{error}");
        return Err(AccessError::new(
            "ConvertSidToStringSidW",
            text::cannot_read_account_identifier(path_text, detail.as_str()),
        ));
    }
    // What: Check that Windows did not report success with a null string.
    // Why: Reading through a null pointer would end the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (raw.isNull()) return fail(pathText, 'empty SID text');
    // ```
    if raw.is_null() {
        return Err(AccessError::new(
            "ConvertSidToStringSidW",
            text::cannot_read_account_identifier(path_text, "Windows returned no SID text"),
        ));
    }
    // SAFETY: Windows returned a null-terminated wide string in `raw`.
    let copied = unsafe { raw.to_string() };
    // SAFETY: the pointer came from ConvertSidToStringSidW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(raw.0.cast())));
    }
    // What: Return the copied account text or a failure with the path.
    // Why: Only valid UTF-16 text can be compared with the trusted account list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (copied.isErr()) return fail(pathText, String(copied.error));
    // return copied.value;
    // ```
    match copied {
        Ok(value) => {
            return Ok(value);
        }
        Err(error) => {
            // What: Build the conversion error detail once.
            // Why: The rule-core sentence borrows the detail text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const detail: string = String(error);
            // ```
            let detail: String = format!("{error}");
            return Err(AccessError::new(
                "ConvertSidToStringSidW",
                text::cannot_read_account_identifier(path_text, detail.as_str()),
            ));
        }
    }
}

/// What:
///     `read_access_entries` turns an ACL into the raw entries the shared decision reads.
/// Why:
///     The shared decision must run on Linux without Windows ACL structures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAccessEntries(dacl: ACL, pathText: string): AccessEntry[]
/// ```
fn read_access_entries(
    dacl: *mut ACL,
    path_text: &str,
) -> Result<Vec<AccessEntry>, AccessError> {
    // What: Hold the ACL's size record.
    // Why: GetAclInformation fills its entry count here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let info: ACL_SIZE_INFORMATION = { AceCount: 0, ... };
    // ```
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
    // What: Refuse an ACL whose size record cannot be read.
    // Why: An unreadable list must never be treated as an empty safe list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (infoOk.isErr()) return fail(pathText, 'cannot read ACL information');
    // ```
    if info_ok.is_err() {
        return Err(AccessError::new(
            "GetAclInformation",
            text::cannot_read_access_entries(path_text, "Windows refused the entry list"),
        ));
    }
    // What: Start with no entries collected.
    // Why: The list is filled in Windows' stored order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: AccessEntry[] = [];
    // ```
    let mut entries: Vec<AccessEntry> = Vec::new();
    // What: Walk every entry index below Windows' count.
    // Why: Each allow entry must be judged and each unknown kind must fail closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < info.AceCount; index++) { ... }
    // ```
    for index in 0..info.AceCount {
        // What: Hold the pointer GetAce fills for this iteration.
        // Why: The pointer is inspected as one access entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let acePointer: unknown = null;
        // ```
        let mut ace_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        // SAFETY: the index is below AceCount and the pointer receives one ACE.
        let got_ace = unsafe { GetAce(dacl, index, &mut ace_ptr) };
        // What: Refuse the whole list when one entry cannot be read.
        // Why: Skipping an unreadable entry could hide a writer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (gotAce.isErr()) return fail(pathText, 'cannot read one entry');
        // ```
        if got_ace.is_err() {
            return Err(AccessError::new(
                "GetAce",
                text::cannot_read_access_entries(path_text, "Windows refused one entry"),
            ));
        }
        // What: Read the entry as the allowed-entry layout, which starts with the common header.
        // Why: Every ACE begins with the same kind, flags and size fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ace = acePointer as AccessAllowedAce;
        // ```
        let ace: *const ACCESS_ALLOWED_ACE = ace_ptr.cast();
        // SAFETY: the ACE pointer is valid for this iteration.
        let ace_type: u8 = unsafe { (*ace).Header.AceType };
        // SAFETY: the ACE pointer is valid for this iteration.
        let flags: u8 = unsafe { (*ace).Header.AceFlags };
        // What: Start with no rights mask and no account text for non-allow entries.
        // Why: Deny and unknown entries do not carry a judged account or mask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let mask: number = 0;
        // let accountSid: string = '';
        // ```
        let mut mask: u32 = 0;
        let mut account_sid: String = String::new();
        // What: Read mask and account only for an allow entry.
        // Why: Only allow entries can grant another account access.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aceType === ACE_TYPE_ALLOW) { ... }
        // ```
        if ace_type == ACE_TYPE_ALLOW {
            // SAFETY: the ACE is an allow entry and carries the mask field.
            mask = unsafe { (*ace).Mask };
            // SAFETY: the allow ACE stores its account SID right after the header and mask.
            let sid: PSID = unsafe { PSID((&raw const (*ace).SidStart) as *mut std::ffi::c_void) };
            // What: Turn the allow entry's SID into text the shared decision can compare.
            // Why: An unreadable SID must fail closed with the path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // accountSid = sidToText(sid, pathText);
            // ```
            account_sid = sid_to_text(sid, path_text)?;
        }
        // What: Append this raw entry to the list.
        // Why: The shared decision sees every entry and its order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push({ aceType, flags, mask, accountSid });
        // ```
        entries.push(AccessEntry {
            ace_type,
            flags,
            mask,
            account_sid,
        });
    }
    // What: Hand the complete entry list to the caller.
    // Why: The shared decision judges all entries together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return Ok(entries);
}

/// What:
///     `rights_from_descriptor` reads the protected bit,
///     owner text and access entries from one security descriptor and judges them.
/// Why:
///     One inner function lets `inspect_dacl` free the descriptor once on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rightsFromDescriptor(descriptor: PSECURITY_DESCRIPTOR, owner: PSID, dacl: *ACL, pathText: string): FolderRights
/// ```
fn rights_from_descriptor(
    descriptor: PSECURITY_DESCRIPTOR,
    owner: PSID,
    dacl: *mut ACL,
    path_text: &str,
) -> Result<FolderRights, AccessError> {
    // What: Hold the descriptor's control word and revision.
    // Why: The protected bit lives in the control word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let controlRaw = 0;
    // let revision = 0;
    // ```
    let mut control_raw: u16 = 0;
    let mut revision: u32 = 0;
    // SAFETY: the descriptor is valid while its control word is read.
    let control_ok =
        unsafe { GetSecurityDescriptorControl(descriptor, &mut control_raw, &mut revision) }
            .is_ok();
    // What: Read the protected bit only when Windows reported the control word.
    // Why: An unreadable control word must not count as protected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const protectedFlag: boolean = controlOk && (controlRaw & SE_DACL_PROTECTED) !== 0;
    // ```
    let protected_flag: bool =
        control_ok && (SECURITY_DESCRIPTOR_CONTROL(control_raw).0 & SE_DACL_PROTECTED.0) != 0;
    // What: Choose between no owner and a converted owner SID text.
    // Why: A null owner SID means Windows returned none, which is untrusted,
    // and converting a present owner can fail and must fail closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownerText: string | undefined = owner.isNull() ? undefined : sidToText(owner, pathText);
    // ```
    let owner_text: Option<String> = if owner.0.is_null() {
        // What: `None` marks that Windows returned no owner SID.
        // Why: The shared decision treats a missing owner as untrusted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        None
    } else {
        // What: `Some(...)` wraps the converted owner SID text.
        // Why: A present owner must be judged against the trusted account list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sidToText(owner, pathText);
        // ```
        Some(sid_to_text(owner, path_text)?)
    };
    // What: Refuse a path whose permissions list is missing.
    // Why: No list means no account is granted and nothing can be judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dacl === null) return fail(pathText, 'has no DACL');
    // ```
    if dacl.is_null() {
        return Err(AccessError::new(
            "inspecting a folder",
            text::folder_has_no_dacl(path_text),
        ));
    }
    // What: Read every raw access entry in Windows' stored order.
    // Why: The shared decision needs the full list to fail closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: AccessEntry[] = readAccessEntries(dacl, pathText);
    // ```
    let entries: Vec<AccessEntry> = read_access_entries(dacl, path_text)?;
    // What: Judge the raw facts through the one shared decision.
    // Why: Service and command callers must never reach their own verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return classifyFolderRights(protectedFlag, ownerText, entries, PROGRAM_READER_SIDS);
    // ```
    return Ok(classify_folder_rights(
        protected_flag,
        owner_text.as_deref(),
        entries.as_slice(),
        &PROGRAM_READER_SIDS,
    ));
}

/// What:
///     `inspect_dacl` reads one path's owner and DACL and returns the shared judged rights.
/// Why:
///     Both the service and the commands read every path through this one Windows call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectDacl(path: Path): FolderRights
/// ```
pub fn inspect_dacl(path: &Path) -> Result<FolderRights, AccessError> {
    // What: Build the path text used in failure messages.
    // Why: Windows' error code alone does not say which folder failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathText: string = String(path);
    // ```
    let path_text: String = path.display().to_string();
    // What: Turn the path into the wide text Win32 takes.
    // Why: GetNamedSecurityInfoW takes UTF-16 path text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide: HSTRING = new HSTRING(pathText);
    // ```
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // What: Hold the native descriptor, DACL pointer and owner pointer Windows fills.
    // Why: They stay valid until the descriptor is freed below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let descriptor: PSECURITY_DESCRIPTOR = null;
    // let dacl: *ACL = null;
    // let owner: PSID = null;
    // ```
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
    // What: Refuse the path when Windows cannot read its owner and rights.
    // Why: The caller must see the path and Windows' error code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status !== ERROR_SUCCESS) return fail(pathText, status);
    // ```
    if status != ERROR_SUCCESS {
        return Err(AccessError::with_code(
            "GetNamedSecurityInfoW",
            status.0 as i32,
            text::cannot_read_owner_and_rights(path_text.as_str(), status.0),
        ));
    }
    // What: Read and judge the descriptor before freeing it.
    // Why: The owner and DACL pointers are only valid while the descriptor lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = rightsFromDescriptor(descriptor, owner, dacl, pathText);
    // ```
    let judged: Result<FolderRights, AccessError> =
        rights_from_descriptor(descriptor, owner, dacl, path_text.as_str());
    // SAFETY: the descriptor came from GetNamedSecurityInfoW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What: Return the judged rights or the reading failure.
    // Why: The caller gets one result after the descriptor has been released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return judged;
    // ```
    return judged;
}

/// What:
///     `inspect_folder_state` says whether a path is missing,
///     not a folder,
///     a link,
///     or an ordinary folder with judged rights.
/// Why:
///     The data folder check and removal must tell these states apart without duplicate metadata code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectFolderState(path: Path): FolderState
/// ```
pub fn inspect_folder_state(path: &Path) -> Result<FolderState, AccessError> {
    // What: Ask Windows for the path's own metadata without following a link.
    // Why: A link or junction must be recognized before its rights are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fs.lstatSync(path);
    // ```
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(FolderState::Missing);
        }
        Err(error) => {
            return Err(AccessError::io("inspecting a folder", &error));
        }
    };
    // What: Check for the reparse bit before the folder kind.
    // Why: A junction to a folder reports itself as a link and must not be followed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((metadata.fileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) !== 0) return { kind: 'link' };
    // ```
    if (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
        return Ok(FolderState::Link);
    }
    // What: Check whether the path is a folder.
    // Why: A plain file at a folder path is not a trusted folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isDirectory()) return { kind: 'not_folder' };
    // ```
    if !metadata.is_dir() {
        return Ok(FolderState::NotFolder);
    }
    // What: Read and judge the folder's owner and access entries.
    // Why: Only an ordinary folder reaches the security read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'directory', rights: inspectDacl(path) };
    // ```
    let rights: FolderRights = inspect_dacl(path)?;
    return Ok(FolderState::Directory(rights));
}

/// What:
///     `path_is_admin_only_folder` says whether only the system account,
///     administrators or TrustedInstaller can read or change a folder.
/// Why:
///     Removal reads stored answers only from a folder Windows and administrators alone can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathIsAdminOnlyFolder(path: Path): boolean
/// ```
pub fn path_is_admin_only_folder(path: &Path) -> Result<bool, AccessError> {
    // What: Inspect the path's kind and rights through the one shared reader.
    // Why: Missing paths, files and links are never trusted admin-only folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = inspectFolderState(path);
    // ```
    let state: FolderState = inspect_folder_state(path)?;
    // What: Judge only an ordinary folder's rights and refuse every other state.
    // Why: The removal asks one boolean question and gets false for anything questionable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.kind !== 'directory') return false;
    // return folderIsAdminOnlyWritable(state.rights);
    // ```
    match state {
        FolderState::Directory(rights) => {
            return Ok(folder_is_admin_only_writable(&rights));
        }
        FolderState::Missing | FolderState::NotFolder | FolderState::Link => {
            return Ok(false);
        }
    }
}

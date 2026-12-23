//! What:
//!     The service data folder and state file creation,
//!     repair and permission checks.
//! Why:
//!     An ordinary user may create or own %ProgramData%\\wfwc first,
//!     so the service takes it only when owner and rights are right and install repairs it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ensureDataFolder(): void
//! export function repairDataFolder(): boolean
//! export function checkDataFolder(): void
//! export function checkStateFile(path: string): void
//! ```

/// What:
///     `std::os::windows::fs::MetadataExt` reads Windows file attributes for link checks.
/// Why:
///     The data folder and state file must not be links or junctions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.lstatSync(...).isSymbolicLink().
/// ```
use std::os::windows::fs::MetadataExt;
/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     The data folder,
///     state file and repaired paths are filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `crate::win::acl::{ DATA_FOLDER_SDDL, data_folder, state_file_path }` name the paths and protected ACL text.
/// Why:
///     These functions repair and check the one owned data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DATA_FOLDER_SDDL, dataFolder, stateFilePath } from './acl';
/// ```
use crate::win::acl::{
    DATA_FOLDER_SDDL,
    apply_system_admin_dacl,
    data_folder,
    state_file_path,
};
/// What:
///     `crate::win::acl::{ DaclReport, inspect_dacl }` read and judge one path's owner and access entries.
/// Why:
///     The folder and state file checks use the shared report through acl.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DaclReport, inspectDacl } from './acl';
/// ```
use crate::win::acl::{
    DaclReport,
    inspect_dacl,
};
/// What:
///     `folder_permission_text` holds every folder refusal sentence a person reads.
/// Why:
///     The words live in rule core with accepted testdata rather than in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as text from 'wfwc-rule-core/folder_permission_text';
/// ```
use wfwc_rule_core::folder_permission_text as text;
/// What:
///     `access_is_trusted_only, folder_is_admin_only_writable` are the one shared rights decisions.
/// Why:
///     The service data folder and state file ask the same decision the removal asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { accessIsTrustedOnly, folderIsAdminOnlyWritable } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FolderState,
    access_is_trusted_only,
    folder_is_admin_only_writable,
    inspect_folder_state,
};
/// What:
///     `windows::Win32::Foundation::{ ERROR_SUCCESS, HLOCAL, LocalFree }` carry the error value and free allocations.
/// Why:
///     The repaired ACL and owner SID allocations are freed once.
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
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW }`
///     build and apply the protected owner and DACL.
/// Why:
///     Install repairs the folder owner and rights in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security-descriptor calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    ConvertStringSidToSidW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `windows::Win32::Security::{ ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID }`
///     hold the descriptor,
///     DACL and SID for the repair call.
/// Why:
///     The repair sets owner and protected DACL together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 ACL and SID types.
/// ```
use windows::Win32::Security::{
    ACL,
    DACL_SECURITY_INFORMATION,
    GetSecurityDescriptorDacl,
    OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    PSID,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     The repair calls take wide paths,
///     SDDL text and SID text.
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
///     `ensure_data_folder` creates the data folder when absent and applies the protected system-and-admin DACL.
/// Why:
///     A first start creates the folder with permissions ordinary users cannot use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureDataFolder(): void
/// ```
pub fn ensure_data_folder() -> Result<(), String> {
    let folder: PathBuf = data_folder();
    if is_reparse_point(folder.as_path())? {
        // What: Turn the data folder path into text for the accepted refusal sentence.
        // Why: The rule-core sentence names the link blocking folder creation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(folder);
        // ```
        let path_text: String = folder.display().to_string();
        return Err(text::data_folder_is_link_for_create(path_text.as_str()));
    }
    if folder.exists() {
        return check_data_folder();
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        // What: Turn the folder path and system error into accepted text arguments.
        // Why: The rule-core sentence names where creation failed and why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(folder); const detail: string = String(error);
        // ```
        let path_text: String = folder.display().to_string();
        let detail: String = error.to_string();
        return Err(text::cannot_create_data_folder(
            path_text.as_str(),
            detail.as_str(),
        ));
    }
    apply_system_admin_dacl(folder.as_path())?;
    return check_data_folder();
}
/// What:
///     `is_reparse_point` says whether a path itself is a symlink or junction.
/// Why:
///     The service must not follow a link someone placed where its data folder or state file belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isReparsePoint(path: string): boolean
/// ```
pub(crate) fn is_reparse_point(path: &Path) -> Result<bool, String> {
    /// What:
    ///     `FILE_ATTRIBUTE_REPARSE_POINT` is the Windows attribute bit marking links and junctions.
    /// Why:
    ///     The service must not follow a link someone placed at its data folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FILE_ATTRIBUTE_REPARSE_POINT = 0x400;
    /// ```
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            // What: Turn the path and system error into accepted text arguments.
            // Why: The rule-core sentence names which path could not be inspected.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pathText: string = String(path); const detail: string = String(error);
            // ```
            let path_text: String = path.display().to_string();
            let detail: String = error.to_string();
            return Err(text::cannot_inspect_path(
                path_text.as_str(),
                detail.as_str(),
            ));
        }
    };
    return Ok((metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0);
}
/// What:
///     `repair_data_folder` lets an administrator install take over a wrong data folder and forget its state file.
/// Why:
///     An ordinary user may have created %ProgramData%\wfwc first and stayed its owner;
///     install puts owner and rights right and does not trust the old stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairDataFolder(): boolean
/// ```
pub fn repair_data_folder() -> Result<RepairReport, String> {
    return repair_data_folder_at(data_folder().as_path(), state_file_path().as_path());
}

/// What:
///     `RepairReport` says whether the data folder changed and which entries were renamed untouched.
/// Why:
///     Install names what it renamed so the person knows where old files went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairReport = { repaired: boolean; renamed: string[] };
/// ```
pub struct RepairReport {
    /// Whether the folder owner or rights were repaired.
    pub repaired: bool,
    /// The names of entries renamed untouched inside the folder.
    pub renamed: Vec<String>,
}

/// What:
///     `repair_data_folder_at` repairs one data folder and renames its old entries only when it was untrusted.
/// Why:
///     Re-running setup over a trusted folder must keep every stored answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairDataFolderAt(folder: string, state: string): RepairReport
/// ```
pub fn repair_data_folder_at(
    folder: &Path,
    state: &Path,
) -> Result<RepairReport, String> {
    if is_reparse_point(folder)? {
        let target_name: String = move_data_path_aside(folder, "link")?;
        std::fs::create_dir_all(folder).map_err(|error| {
            // What: Turn the folder path and system error into accepted text arguments.
            // Why: The rule-core sentence names where creation failed and why.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pathText: string = String(folder); const detail: string = String(error);
            // ```
            let path_text: String = folder.display().to_string();
            let detail: String = error.to_string();
            return text::cannot_create_path(path_text.as_str(), detail.as_str());
        })?;
        apply_system_admin_dacl(folder)?;
        return Ok(RepairReport {
            repaired: true,
            renamed: vec![target_name],
        });
    }
    if let Ok(metadata) = std::fs::symlink_metadata(folder)
        && !metadata.is_dir()
    {
        let target_name: String = move_data_path_aside(folder, "file")?;
        std::fs::create_dir_all(folder).map_err(|error| {
            // What: Turn the folder path and system error into accepted text arguments.
            // Why: The rule-core sentence names where creation failed and why.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pathText: string = String(folder); const detail: string = String(error);
            // ```
            let path_text: String = folder.display().to_string();
            let detail: String = error.to_string();
            return text::cannot_create_path(path_text.as_str(), detail.as_str());
        })?;
        apply_system_admin_dacl(folder)?;
        return Ok(RepairReport {
            repaired: true,
            renamed: vec![target_name],
        });
    }
    if !folder.exists() {
        std::fs::create_dir_all(folder).map_err(|error| {
            // What: Turn the folder path and system error into accepted text arguments.
            // Why: The rule-core sentence names where creation failed and why.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pathText: string = String(folder); const detail: string = String(error);
            // ```
            let path_text: String = folder.display().to_string();
            let detail: String = error.to_string();
            return text::cannot_create_path(path_text.as_str(), detail.as_str());
        })?;
        apply_system_admin_dacl(folder)?;
        return Ok(RepairReport {
            repaired: true,
            renamed: Vec::new(),
        });
    }
    let already_good: bool = check_data_folder_at(folder).is_ok();
    if already_good {
        return Ok(RepairReport {
            repaired: false,
            renamed: Vec::new(),
        });
    }
    apply_admin_owner_and_dacl(folder)?;
    let mut renamed: Vec<String> = Vec::new();
    let entries = std::fs::read_dir(folder).map_err(|error| {
        // What: Turn the folder path and system error into accepted text arguments.
        // Why: The rule-core sentence names which folder could not be listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(folder); const detail: string = String(error);
        // ```
        let path_text: String = folder.display().to_string();
        let detail: String = error.to_string();
        return text::cannot_list_folder(path_text.as_str(), detail.as_str());
    })?;
    for item in entries {
        let Ok(entry) = item else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let mut target_name: String = format!("{name}.untrusted");
        let mut counter: u32 = 1;
        while folder.join(target_name.as_str()).exists() {
            target_name = format!("{name}.untrusted-{counter}");
            counter = counter.saturating_add(1);
        }
        let from: PathBuf = entry.path();
        let to: PathBuf = folder.join(target_name.as_str());
        if std::fs::rename(&from, &to).is_ok() {
            renamed.push(target_name);
        }
    }
    let _ = state;
    return Ok(RepairReport {
        repaired: true,
        renamed,
    });
}

/// What:
///     `move_data_path_aside` renames a link or file at the data folder path to an unused `.untrusted` sibling.
/// Why:
///     Install must put any ordinary user's path aside untouched and still make its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveDataPathAside(folder: string, kind: string): string
/// ```
fn move_data_path_aside(
    folder: &Path,
    kind: &str,
) -> Result<String, String> {
    let parent: &Path = folder.parent().unwrap_or_else(|| return Path::new("."));
    let base: String = folder
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut target_name: String = format!("{base}.untrusted");
    let mut counter: u32 = 1;
    while parent.join(target_name.as_str()).exists() {
        target_name = format!("{base}.untrusted-{counter}");
        counter = counter.saturating_add(1);
    }
    std::fs::rename(folder, parent.join(target_name.as_str())).map_err(|error| {
        // What: Turn the system error into the accepted sentence's detail.
        // Why: The rule-core sentence names the item kind and why moving failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail: string = String(error);
        // ```
        let detail: String = error.to_string();
        return text::cannot_move_data_path_aside(kind, detail.as_str());
    })?;
    return Ok(target_name);
}

/// What:
///     `apply_admin_owner_and_dacl` sets Administrators as owner and writes the protected system-and-admin DACL.
/// Why:
///     An administrator repair makes the data folder owned and usable only by trusted accounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAdminOwnerAndDacl(path: string): void
/// ```
fn apply_admin_owner_and_dacl(path: &Path) -> Result<(), String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let sddl: HSTRING = HSTRING::from(DATA_FOLDER_SDDL);
    // SAFETY: the SDDL string outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        // What: Turn the Windows error into accepted text detail.
        // Why: The rule-core sentence says the permission text itself was refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail: string = String(error);
        // ```
        let detail: String = error.to_string();
        return Err(text::cannot_build_data_acl(detail.as_str()));
    }
    let mut present = windows::core::BOOL(0);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);
    // SAFETY: the descriptor is valid while the call reads its DACL.
    let got =
        unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) };
    if got.is_err() || !present.as_bool() {
        // SAFETY: the descriptor came from the conversion call and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        return Err(text::built_acl_has_no_dacl().to_string());
    }
    let admin_text: HSTRING = HSTRING::from("S-1-5-32-544");
    let mut admin_sid: PSID = PSID::default();
    // SAFETY: the SID text outlives the call and the SID is freed below.
    if let Err(error) =
        unsafe { ConvertStringSidToSidW(PCWSTR(admin_text.as_ptr()), &mut admin_sid) }
    {
        // SAFETY: the descriptor came from the conversion call and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(descriptor.0)));
        }
        // What: Turn the Windows error into accepted text detail.
        // Why: The rule-core sentence says the Administrators account text was refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail: string = String(error);
        // ```
        let detail: String = error.to_string();
        return Err(text::cannot_parse_administrators_sid(detail.as_str()));
    }
    let wide: HSTRING = HSTRING::from(path.as_os_str());
    // SAFETY: the wide path, SID and descriptor's DACL outlive the call.
    let status = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION
                | DACL_SECURITY_INFORMATION
                | PROTECTED_DACL_SECURITY_INFORMATION,
            Some(admin_sid),
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: the SID and descriptor are owned allocations freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(admin_sid.0)));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if status != ERROR_SUCCESS {
        // What: Turn the folder path into text for the accepted refusal sentence.
        // Why: The rule-core sentence names the folder and Windows' error number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText: string = String(path);
        // ```
        let path_text: String = path.display().to_string();
        return Err(text::cannot_repair_data_folder(
            path_text.as_str(),
            status.0,
        ));
    }
    return Ok(());
}
/// What:
///     `check_data_folder` verifies the data folder is protected and allows only SYSTEM and Administrators.
/// Why:
///     The folder is checked at every start before the service trusts the stored answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkDataFolder(): void
/// ```
pub fn check_data_folder() -> Result<(), String> {
    return check_data_folder_at(data_folder().as_path());
}

/// What:
///     `check_data_folder_at` checks one folder's owner and protected DACL.
/// Why:
///     Install and the service check the same rules,
///     and tests use a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkDataFolderAt(folder: string): void
/// ```
pub fn check_data_folder_at(folder: &Path) -> Result<(), String> {
    // What: Turn the data folder path into text for the accepted refusal sentences.
    // Why: Every refusal below names the folder the person can repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathText: string = String(folder);
    // ```
    let path_text: String = folder.display().to_string();
    // What: Inspect the folder's kind and rights through the one shared Windows reader.
    // Why: A link, file or missing path must never count as a trusted data folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state: FolderState = inspectFolderState(folder);
    // ```
    let state: FolderState =
        inspect_folder_state(folder).map_err(|error| return error.message().to_string())?;
    // What: Judge the folder by its state.
    // Why: Only an ordinary folder with the shared admin-only decision is trusted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (state.kind) { ... }
    // ```
    match state {
        FolderState::Link => {
            return Err(text::data_folder_is_link_for_trust(path_text.as_str()));
        }
        FolderState::Missing | FolderState::NotFolder => {
            return Err(text::data_folder_not_a_folder(path_text.as_str()));
        }
        FolderState::Directory(report) => {
            if !report.protected || !report.owner_trusted {
                return Err(text::data_folder_wrong_owner(path_text.as_str()));
            }
            if !folder_is_admin_only_writable(&report) {
                return Err(text::data_folder_not_admin_only(path_text.as_str()));
            }
            return Ok(());
        }
    }
}
/// What:
///     `check_state_file` verifies the state file allows only SYSTEM and Administrators and is not a link.
/// Why:
///     The state file is checked at every start beside its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkStateFile(path: string): void
/// ```
pub fn check_state_file(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    // What: Turn the state file path into text for the accepted refusal sentences.
    // Why: Every refusal below names the file the person can remove or repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathText: string = String(path);
    // ```
    let path_text: String = path.display().to_string();
    if is_reparse_point(path)? {
        return Err(text::state_file_is_link(path_text.as_str()));
    }
    // What: Read and judge the state file's owner and entries once.
    // Why: The shared decision answers whether only trusted accounts may use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report: DaclReport = inspectDacl(path);
    // ```
    let report: DaclReport = inspect_dacl(path)?;
    if !access_is_trusted_only(&report) {
        return Err(text::state_file_not_admin_only(path_text.as_str()));
    }
    return Ok(());
}

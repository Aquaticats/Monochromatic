//! Controls for the Windows owner and DACL checks.

use crate::win::acl_data_folder::{
    RepairReport,
    repair_data_folder_at,
};
use crate::win::acl_inspect::{
    DaclReport,
    inspect_dacl,
};
use std::path::PathBuf;
use windows::Win32::Foundation::{
    ERROR_SUCCESS as ACL_SUCCESS,
    HLOCAL as AclHlocal,
    LocalFree as AclLocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW as AclSddlToDescriptor,
    SDDL_REVISION_1 as ACL_SDDL_REV,
    SE_FILE_OBJECT as ACL_FILE_OBJECT,
    SetNamedSecurityInfoW as AclSetNamedSecurityInfo,
};
use windows::Win32::Security::{
    ACL as AclAcl,
    DACL_SECURITY_INFORMATION as ACL_DACL_INFO,
    GetSecurityDescriptorDacl as AclGetDescriptorDacl,
    OWNER_SECURITY_INFORMATION as ACL_OWNER_INFO,
    PROTECTED_DACL_SECURITY_INFORMATION as ACL_PROTECTED_DACL,
    PSECURITY_DESCRIPTOR as AclDescriptor,
};
use windows::core::PCWSTR as AclPcwstr;

/// Creates one test folder and applies one SDDL security descriptor to it.
fn folder_with_sddl(
    name: &str,
    sddl: &str,
    owner_sid: Option<&str>,
) -> (PathBuf, PathBuf) {
    let folder: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).expect("create test folder");
    let root: PathBuf = folder.clone();
    let mut descriptor: AclDescriptor = AclDescriptor::default();
    let sddl_text: AclString = AclString::from(sddl);
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        AclSddlToDescriptor(
            AclPcwstr(sddl_text.width.as_ptr()),
            ACL_SDDL_REV,
            &mut descriptor,
            None,
        )
    };
    assert!(converted.is_ok(), "parse test SDDL");
    let mut present = windows::core::BOOL(0);
    let mut dacl: *mut AclAcl = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);
    // SAFETY: the descriptor is valid while its DACL is read.
    assert!(
        unsafe { AclGetDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) }
            .is_ok()
    );
    let folder_text: AclString = AclString::from(folder.to_str().expect("utf8 path"));
    let owner_text: AclString = AclString::from(owner_sid.unwrap_or("S-1-5-32-544"));
    let mut owner_psid: windows::Win32::Security::PSID = windows::Win32::Security::PSID::default();
    // SAFETY: the SID text outlives the call and the SID is freed below.
    assert!(
        unsafe {
            windows::Win32::Security::Authorization::ConvertStringSidToSidW(
                AclPcwstr(owner_text.width.as_ptr()),
                &mut owner_psid,
            )
        }
        .is_ok()
    );
    enable_restore_privilege();
    // SAFETY: all pointers stay valid through the call.
    let status = unsafe {
        AclSetNamedSecurityInfo(
            AclPcwstr(folder_text.width.as_ptr()),
            ACL_FILE_OBJECT,
            ACL_DACL_INFO | ACL_PROTECTED_DACL | ACL_OWNER_INFO,
            Some(owner_psid),
            None,
            Some(dacl),
            None,
        )
    };
    assert_eq!(status, ACL_SUCCESS);
    // SAFETY: the SID and descriptor are owned allocations freed once.
    unsafe {
        let _ = AclLocalFree(Some(AclHlocal(owner_psid.0)));
        let _ = AclLocalFree(Some(AclHlocal(descriptor.0)));
    }
    return (root, folder);
}

/// A small UTF-16 helper with a terminating zero for the test Win32 calls.
struct AclString {
    width: Vec<u16>,
}

/// Builds a null-terminated UTF-16 copy of one test string.
impl AclString {
    /// Copies `text` into a null-terminated UTF-16 buffer.
    fn from(text: &str) -> Self {
        return Self {
            width: text.encode_utf16().chain(std::iter::once(0)).collect(),
        };
    }
}

/// A program folder every user may write is refused.
#[test]
fn user_write_on_program_folder_is_refused() {
    let (root, folder) = folder_with_sddl(
        "users-write",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FW;;;BU)",
        None,
    );
    let report: DaclReport = inspect_dacl(folder.as_path()).expect("inspect");
    assert!(report.foreign_writer);
    assert!(report.owner_trusted);
    let _ = std::fs::remove_dir_all(root);
}

/// A folder owned by Users is not trusted even when its rights look right.
#[test]
fn owner_users_is_untrusted() {
    let (root, folder) = folder_with_sddl(
        "users-owner",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)",
        Some("S-1-5-32-545"),
    );
    let report: DaclReport = inspect_dacl(folder.as_path()).expect("inspect");
    assert!(!report.owner_trusted);
    let _ = std::fs::remove_dir_all(root);
}

/// Creator owner is allowed only as an inherit-only entry,
/// not as a direct writer.
#[test]
fn creator_owner_only_inherit_only() {
    let (root, folder) = folder_with_sddl(
        "creator-inherit",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;OICI;FA;;;CO)",
        None,
    );
    let report: DaclReport = inspect_dacl(folder.as_path()).expect("inspect");
    assert!(!report.foreign_writer);
    assert!(!report.foreign_allow);
    let _ = std::fs::remove_dir_all(root);
}

/// A data folder check rejects Users even with read-only access.
#[test]
fn data_folder_rejects_users_read() {
    let (root, folder) = folder_with_sddl(
        "data-users-read",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FR;;;BU)",
        None,
    );
    let report: DaclReport = inspect_dacl(folder.as_path()).expect("inspect");
    assert!(report.non_admin_allow);
    let _ = std::fs::remove_dir_all(root);
}

/// Enables SeRestorePrivilege and SeTakeOwnershipPrivilege for this test process.
fn enable_restore_privilege() {
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Security::{
        AdjustTokenPrivileges,
        LUID_AND_ATTRIBUTES,
        LookupPrivilegeValueW,
        SE_PRIVILEGE_ENABLED,
        TOKEN_ADJUST_PRIVILEGES,
        TOKEN_PRIVILEGES,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess,
        OpenProcessToken,
    };
    let mut token = windows::Win32::Foundation::HANDLE::default();
    let _ = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) };
    for name in [
        windows::Win32::Security::SE_RESTORE_NAME,
        windows::Win32::Security::SE_TAKE_OWNERSHIP_NAME,
    ] {
        let mut luid = LUID::default();
        let _ = unsafe { LookupPrivilegeValueW(windows::core::PCWSTR::null(), name, &mut luid) };
        let privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let _ = unsafe { AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None) };
    }
    let _ = token;
}

/// Repairing a trusted data folder keeps its state file.
#[test]
fn repair_keeps_trusted_state() {
    let (root, folder) = folder_with_sddl("repair-good", "D:P(A;;FA;;;SY)(A;;FA;;;BA)", None);
    let state = folder.join("service-state.json");
    std::fs::write(&state, "{\"version\":2}\n").expect("write state");
    let report: RepairReport =
        repair_data_folder_at(folder.as_path(), state.as_path()).expect("repair");
    assert!(!report.repaired);
    assert!(state.exists());
    assert_eq!(
        std::fs::read_to_string(&state).expect("read state"),
        "{\"version\":2}\n"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// Repairing an untrusted data folder renames its state file and names it.
#[test]
fn repair_renames_untrusted_state() {
    let (root, folder) = folder_with_sddl(
        "repair-bad",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FW;;;BU)",
        None,
    );
    let state = folder.join("service-state.json");
    std::fs::write(&state, "bad\n").expect("write state");
    let report: RepairReport =
        repair_data_folder_at(folder.as_path(), state.as_path()).expect("repair");
    assert!(report.repaired);
    assert!(!state.exists());
    assert!(
        report
            .renamed
            .iter()
            .any(|name| return name.contains("service-state.json.untrusted"))
    );
    assert!(folder.join("service-state.json.untrusted").exists());
    let _ = std::fs::remove_dir_all(root);
}

/// Recording a start failure leaves a user-made hard link untouched and never creates a missing data folder.
#[test]
fn start_failure_record_does_not_follow_links_or_create_the_folder() {
    let root: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\start-failure-{}",
        std::process::id()
    ));
    let user_folder: PathBuf = root.join("wfwc");
    std::fs::create_dir_all(&user_folder).expect("create user folder");
    let target: PathBuf = user_folder.join("important.txt");
    std::fs::write(&target, "keep me").expect("write target");
    let hard_link: PathBuf = user_folder.join("last-start-failure.txt");
    std::fs::hard_link(&target, &hard_link).expect("create hard link");
    let missing_root: PathBuf = root.join("missing-root");
    std::fs::create_dir_all(&missing_root).expect("create missing root");
    let original: Option<std::ffi::OsString> = std::env::var_os("ProgramData");
    // SAFETY: this test runs alone and restores ProgramData before returning.
    unsafe {
        std::env::set_var("ProgramData", root.as_os_str());
    }
    crate::win::registry_start_failure::record_start_failure("cannot read state file");
    let recorded: Option<String> = crate::win::registry_start_failure::read_start_failure();
    // SAFETY: this test runs alone and restores ProgramData before returning.
    unsafe {
        std::env::set_var("ProgramData", missing_root.as_os_str());
    }
    crate::win::registry_start_failure::record_start_failure("missing folder reason");
    let folder_created: bool = missing_root.join("wfwc").exists();
    // SAFETY: this test restores the original environment value before returning.
    unsafe {
        match original {
            Some(value) => std::env::set_var("ProgramData", value),
            None => std::env::remove_var("ProgramData"),
        }
    }
    let target_text: String = std::fs::read_to_string(&target).expect("read target");
    crate::win::registry_start_failure::clear_start_failure();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        target_text, "keep me",
        "hard-linked target must stay untouched"
    );
    assert!(
        recorded.as_deref() == Some("cannot read state file"),
        "reason should be readable from the registry, got {recorded:?}"
    );
    assert!(!folder_created, "a missing data folder must not be created");
}

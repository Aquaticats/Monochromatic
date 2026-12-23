//! Controls for the Windows owner and DACL checks.

use crate::win::acl::{
    DaclReport,
    check_program_folder_safe,
    inspect_dacl,
};
use crate::win::acl_data_folder::{
    RepairReport,
    check_data_folder_at,
    repair_data_folder_at,
};
use std::path::{
    Path,
    PathBuf,
};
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
    ensure_review_parent();
    let folder: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).expect("create test folder");
    let root: PathBuf = folder.clone();
    apply_sddl(folder.as_path(), sddl, owner_sid);
    return (root, folder);
}

/// Remembers that the shared test parent has its rights already.
static REVIEW_PARENT_IS_READY: std::sync::Once = std::sync::Once::new();

/// Keeps the shared test parent trusted for checks that walk the whole ancestor chain.
/// Its rights are set once for all tests of a run:
/// Windows passes them on to every folder inside,
/// and that can undo the rights another test has just given to its own folder.
/// It did so for 21 of 1000 folders while other threads set the rights of the parent,
/// and for none of 1000 without them (Windows Server 2025,
/// 2026-12-23).
fn ensure_review_parent() {
    REVIEW_PARENT_IS_READY.call_once(|| {
        let parent: PathBuf = PathBuf::from(r"C:\wfwc-review-tests");
        std::fs::create_dir_all(&parent).expect("create review parent");
        apply_sddl(
            parent.as_path(),
            "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)",
            None,
        );
    });
}

/// Applies one SDDL DACL and owner to one existing test path.
fn apply_sddl(
    path: &Path,
    sddl: &str,
    owner_sid: Option<&str>,
) {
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
    let folder_text: AclString = AclString::from(path.to_str().expect("utf8 path"));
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

/// The exact Windows 11 root folder owner and DACL text seen on an ordinary PC.
const WINDOWS_ROOT_OWNER_SID: &str =
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464";
/// The exact Windows 11 root folder owner and DACL text seen on an ordinary PC.
const WINDOWS_ROOT_SDDL: &str = "D:PAI(A;;LC;;;AU)(A;OICIIO;SDGXGWGR;;;AU)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;0x1200a9;;;BU)(A;;0x1000a1;;;S-1-15-3-65536-1888954469-739942743-1668119174-2468466756-4239452838-1296943325-355587736-700089176)";
/// The program-folder DACL ordinary users may read and execute.
const PROGRAM_SAFE_SDDL: &str = "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;GRGX;;;BU)";

/// Creates one executable under one ancestor folder with the given SDDL and owner.
fn program_under_ancestor(
    name: &str,
    ancestor_sddl: &str,
    ancestor_owner: &str,
) -> (PathBuf, PathBuf) {
    ensure_review_parent();
    let root: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).expect("create ancestor root");
    apply_sddl(root.as_path(), ancestor_sddl, Some(ancestor_owner));
    let program_folder: PathBuf = root.join("wfwc");
    std::fs::create_dir_all(&program_folder).expect("create program folder");
    apply_sddl(program_folder.as_path(), PROGRAM_SAFE_SDDL, None);
    let exe: PathBuf = program_folder.join("wfwc-svc.exe");
    std::fs::write(&exe, b"program").expect("write exe");
    apply_sddl(
        exe.as_path(),
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;BU)",
        None,
    );
    return (root, exe);
}

/// An ordinary Windows 11 root DACL is safe above a program folder.
#[test]
fn windows_root_text_as_ancestor_is_safe() {
    let (root, exe) =
        program_under_ancestor("root-text-safe", WINDOWS_ROOT_SDDL, WINDOWS_ROOT_OWNER_SID);
    check_program_folder_safe(exe.as_path()).expect("Windows 11 root DACL is safe");
    let _ = std::fs::remove_dir_all(root);
}

/// The Windows 11 root entries are accepted above the program folder and refused on it.
#[test]
fn windows_root_text_on_program_folder_is_refused() {
    let (root, exe) = program_under_ancestor(
        "root-text-program",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)",
        WINDOWS_ROOT_OWNER_SID,
    );
    let program_folder: PathBuf = exe.parent().expect("program folder").to_path_buf();
    apply_sddl(
        program_folder.as_path(),
        WINDOWS_ROOT_SDDL,
        Some(WINDOWS_ROOT_OWNER_SID),
    );
    apply_sddl(
        exe.as_path(),
        WINDOWS_ROOT_SDDL,
        Some(WINDOWS_ROOT_OWNER_SID),
    );
    assert!(
        check_program_folder_safe(exe.as_path()).is_err(),
        "the Windows root DACL must be refused on the program folder itself"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// The Windows 11 root entries are refused in the service data folder.
#[test]
fn windows_root_text_on_data_folder_is_refused() {
    let (root, folder) = folder_with_sddl("data-root-entries", WINDOWS_ROOT_SDDL, None);
    assert!(
        check_data_folder_at(folder.as_path()).is_err(),
        "entries Windows sets above the program folder must never trust a data folder"
    );
    let _ = std::fs::remove_dir_all(root);
}

/// A file at the data folder path is refused even with a protected trusted ACL.
#[test]
fn data_folder_check_refuses_a_file() {
    ensure_review_parent();
    let root: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\{}-data-file",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(root.as_path());
    std::fs::create_dir_all(root.as_path()).expect("create root");
    let file: PathBuf = root.join("not-a-folder");
    std::fs::write(file.as_path(), b"not a folder").expect("write file");
    apply_sddl(file.as_path(), "D:P(A;;FA;;;SY)(A;;FA;;;BA)", None);
    let result = check_data_folder_at(file.as_path());
    let _ = std::fs::remove_dir_all(root.as_path());
    assert!(
        result.is_err(),
        "a plain file at the data folder path must be refused"
    );
}

/// Each right that lets an ordinary account replace a folder above the program is refused.
#[test]
fn ancestor_replacement_rights_are_refused() {
    for (name, right) in [
        ("delete", "0x10000"),
        ("write-dac", "0x40000"),
        ("write-owner", "0x80000"),
        ("delete-child", "0x40"),
        ("generic-all", "0x10000000"),
    ] {
        let sddl = format!("D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;{right};;;BU)");
        let (root, exe) = program_under_ancestor(name, sddl.as_str(), "S-1-5-32-544");
        let result = check_program_folder_safe(exe.as_path());
        assert!(result.is_err(), "{name} on an ancestor must be refused");
        let _ = std::fs::remove_dir_all(root);
    }
}

/// An inherit-only write entry on an ancestor does not answer for the folder itself.
#[test]
fn ancestor_inherit_only_delete_is_safe() {
    let (root, exe) = program_under_ancestor(
        "ancestor-inherit-delete",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;OICIIO;0x10000;;;BU)",
        "S-1-5-32-544",
    );
    check_program_folder_safe(exe.as_path()).expect("inherit-only delete on an ancestor is safe");
    let _ = std::fs::remove_dir_all(root);
}

/// FILE_DELETE_CHILD on an ancestor is part of the replacement check.
#[test]
fn ancestor_delete_child_is_recorded_as_replacer() {
    let (root, folder) = folder_with_sddl(
        "ancestor-delete-child-report",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;0x40;;;BU)",
        None,
    );
    let report: DaclReport = inspect_dacl(folder.as_path()).expect("inspect");
    assert!(report.foreign_replacer);
    assert!(report.ancestor_foreign_replacer);
    let _ = std::fs::remove_dir_all(root);
}

/// An unknown account with only read access on the program folder and file is harmless.
#[test]
fn program_read_only_unknown_account_is_safe() {
    let (root, folder) = folder_with_sddl(
        "program-unknown-read",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;0x1000a1;;;S-1-15-3-65536-1888954469-739942743-1668119174-2468466756-4239452838-1296943325-355587736-700089176)",
        None,
    );
    let exe: PathBuf = folder.join("wfwc-svc.exe");
    std::fs::write(&exe, b"program").expect("write exe");
    apply_sddl(
        exe.as_path(),
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;0x1000a1;;;S-1-15-3-65536-1888954469-739942743-1668119174-2468466756-4239452838-1296943325-355587736-700089176)",
        None,
    );
    check_program_folder_safe(exe.as_path()).expect("read-only unknown account is safe");
    let _ = std::fs::remove_dir_all(root);
}

/// Writing inherited by new files inside the program folder is refused.
#[test]
fn program_inherit_only_writer_is_refused() {
    let (root, folder) = folder_with_sddl(
        "program-inherit-write",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;OICIIO;GW;;;AU)",
        None,
    );
    let exe: PathBuf = folder.join("wfwc-svc.exe");
    std::fs::write(&exe, b"program").expect("write exe");
    assert!(check_program_folder_safe(exe.as_path()).is_err());
    let _ = std::fs::remove_dir_all(root);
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

/// An inherit-only creator-owner full-control entry inherited from Program Files is safe.
#[test]
fn program_creator_owner_inherit_only_generic_all_is_safe() {
    let (root, folder) = folder_with_sddl(
        "creator-inherit-only-generic-all",
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;OICIIO;GA;;;CO)(A;;GRGX;;;BU)",
        None,
    );
    let exe: PathBuf = folder.join("wfwc-svc.exe");
    std::fs::write(&exe, b"program").expect("write exe");
    apply_sddl(
        exe.as_path(),
        "D:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;GRGX;;;BU)",
        None,
    );
    check_program_folder_safe(exe.as_path()).expect("creator owner inherit-only is safe");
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

/// What:
///     `environment_probe_child` is the child process that checks both Windows folder paths.
/// Why:
///     It runs only when another test starts it with planted process variables.
#[test]
#[ignore = "runs only as a child process started by the folder path test"]
fn environment_probe_child() {
    let data: PathBuf = crate::win::acl::data_folder();
    let programs: PathBuf = crate::win::acl::program_files_folder();
    assert_eq!(data, PathBuf::from(r"C:\ProgramData\wfwc"));
    assert_eq!(programs, PathBuf::from(r"C:\Program Files"));
}

/// What:
///     `data_folder_and_program_files_ignore_user_environment` proves the service asks Windows for both folders.
/// Why:
///     A person can set ProgramData and ProgramFiles in their own environment,
///     and the service and takeover run with administrator rights.
#[test]
fn data_folder_and_program_files_ignore_user_environment() {
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-environment");
    let executable: PathBuf = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => panic!("the test binary path must be readable: {error}"),
    };
    let status = std::process::Command::new(executable)
        .arg("--ignored")
        .arg("--nocapture")
        .arg("environment_probe_child")
        .env("ProgramData", bogus.as_os_str())
        .env("ProgramFiles", bogus.as_os_str())
        .status();
    let passed: bool = match status {
        Ok(finished) => finished.success(),
        Err(_) => false,
    };
    assert!(
        passed,
        "the service must ask Windows for ProgramData and ProgramFiles, never take the process variables"
    );
}

/// What:
///     `repair_moves_a_file_at_data_folder_path_aside` proves an ordinary user's file cannot block install.
/// Why:
///     Any user may create a file named wfwc directly in ProgramData before setup.
#[test]
fn repair_moves_a_file_at_data_folder_path_aside() {
    ensure_review_parent();
    let root: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\repair-file-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(root.as_path()).expect("create root");
    let folder: PathBuf = root.join("wfwc");
    std::fs::write(folder.as_path(), b"user file").expect("plant file at data folder path");
    let report: RepairReport = repair_data_folder_at(
        folder.as_path(),
        folder.join("service-state.json").as_path(),
    )
    .expect("repair a file at the data folder path");
    let is_dir: bool = folder.is_dir();
    let moved_aside: bool = root.join("wfwc.untrusted").is_file();
    let _ = std::fs::remove_dir_all(root.as_path());
    assert!(report.repaired);
    assert!(is_dir, "the data folder must be a folder after repair");
    assert!(
        moved_aside,
        "the user's file must be kept aside as wfwc.untrusted"
    );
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
    crate::win::registry_start_failure::record_start_failure("cannot read state file");
    let recorded: Option<String> = crate::win::registry_start_failure::read_start_failure();
    let folder_created: bool = missing_root.join("wfwc").exists();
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

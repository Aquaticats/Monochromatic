//! What:
//!     Windows control that removal's data folder path comes from Windows and not the ProgramData variable.
//! Why:
//!     A person can set ProgramData in their own user environment,
//!     and removal runs with an administrator's rights.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test that changes the process variable and checks the path stays the real one.
//! ```

/// What:
///     `PathBuf` owns the expected real data folder path.
/// Why:
///     The check compares the derived path with the folder Windows names.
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
///     `super::data_folder_path` derives the data folder removal reads and deletes.
/// Why:
///     This is the exact function a raised removal calls for that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolderPath } from './uninstall';
/// ```
use super::data_folder_path;
/// What:
///     `super::rules_from_state_file` reads the stored decisions from the data folder's state file.
/// Why:
///     The raised removal uses it to decide what stays and what goes,
///     and it must not read a folder ordinary users own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rulesFromStateFile } from './uninstall';
/// ```
use super::rules_from_state_file;
/// What:
///     `Action, Expiry, Rule, Target, WindowsPath` build the stored decision planted in the untrusted folder.
/// Why:
///     The planted state file must hold a valid decision,
///     so that only the folder it lies in speaks against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `ERROR_SUCCESS, HLOCAL, LocalFree` check the ACL call and free its descriptor.
/// Why:
///     Setting a protected DACL allocates a security descriptor that must be released.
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
///     `ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW`
///     build and apply the protected folder DACL in the positive control.
/// Why:
///     The trusted folder in the positive control must match the service's own protected data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security descriptor calls.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
    SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
/// What:
///     `GetSecurityDescriptorDacl, PSECURITY_DESCRIPTOR` read the DACL out of the built descriptor.
/// Why:
///     SetNamedSecurityInfoW takes the DACL pointer from the descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 DACL accessors.
/// ```
use windows::Win32::Security::{
    GetSecurityDescriptorDacl,
    PSECURITY_DESCRIPTOR,
};
/// What:
///     `HSTRING, PCWSTR` lend wide text to the ACL helper.
/// Why:
///     Applying the service folder's protected DACL needs wide SDDL and path text.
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
///     `data_folder_path_ignores_program_data_variable` proves a user-set variable cannot move removal's folder.
/// Why:
///     A person can set ProgramData for their own programs,
///     and raised removal must not follow it to a folder they own.
#[test]
fn data_folder_path_ignores_program_data_variable() {
    let original: Option<std::ffi::OsString> = std::env::var_os("ProgramData");
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-program-data");
    // SAFETY: this settings test runs alone and restores ProgramData before it returns.
    unsafe {
        std::env::set_var("ProgramData", bogus.as_os_str());
    }
    let derived: PathBuf = data_folder_path();
    // SAFETY: this settings test restores the original ProgramData value before returning.
    unsafe {
        match original {
            Some(value) => std::env::set_var("ProgramData", value),
            None => std::env::remove_var("ProgramData"),
        }
    }
    assert_eq!(
        derived,
        PathBuf::from(r"C:\ProgramData\wfwc"),
        "removal must ask Windows for ProgramData, never take the process variable"
    );
}

/// What:
///     `local_app_data_folder_ignores_local_app_data_variable` proves the person's folder comes from Windows.
/// Why:
///     A person can set LocalAppData in their own environment and removal deletes that person's wfwc folder.
#[test]
fn local_app_data_folder_ignores_local_app_data_variable() {
    let expected: Option<PathBuf> = crate::win::local_app_data_folder();
    let original: Option<std::ffi::OsString> = std::env::var_os("LOCALAPPDATA");
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-local-app-data");
    // SAFETY: this settings test runs alone and restores LocalAppData before returning.
    unsafe {
        std::env::set_var("LOCALAPPDATA", bogus.as_os_str());
    }
    let derived: Option<PathBuf> = crate::win::local_app_data_folder();
    // SAFETY: this settings test restores the original LocalAppData value before returning.
    unsafe {
        match original {
            Some(value) => std::env::set_var("LOCALAPPDATA", value),
            None => std::env::remove_var("LOCALAPPDATA"),
        }
    }
    assert_eq!(
        derived, expected,
        "the person's folder must come from Windows, never from the process variable"
    );
}

/// What:
///     `apply_admin_only_dacl` gives one test folder the service's protected system-and-admin DACL.
/// Why:
///     The positive control needs a folder only trusted accounts can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAdminOnlyDacl(folder: string): void
/// ```
fn apply_admin_only_dacl(folder: &Path) {
    let sddl: HSTRING = HSTRING::from("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)");
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    assert!(converted.is_ok(), "parse test DACL");
    let mut present = windows::core::BOOL(0);
    let mut dacl: *mut windows::Win32::Security::ACL = std::ptr::null_mut();
    let mut defaulted = windows::core::BOOL(0);
    // SAFETY: the descriptor is valid while its DACL is read.
    assert!(
        unsafe { GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted) }
            .is_ok()
    );
    let wide: HSTRING = HSTRING::from(folder.as_os_str());
    // SAFETY: the path and DACL outlive the call and the descriptor frees after it.
    let status = unsafe {
        SetNamedSecurityInfoW(
            PCWSTR(wide.as_ptr()),
            SE_FILE_OBJECT,
            windows::Win32::Security::DACL_SECURITY_INFORMATION
                | windows::Win32::Security::PROTECTED_DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(dacl),
            None,
        )
    };
    // SAFETY: the descriptor came from the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    assert_eq!(status, ERROR_SUCCESS, "set test DACL");
}

/// What:
///     `state_file_in_trusted_data_folder_is_read` is the positive control for the trust check.
/// Why:
///     A check that always refuses would pass the attack test while real wfwc removal lost its answers.
#[test]
fn state_file_in_trusted_data_folder_is_read() {
    let folder: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc");
    let state: PathBuf = folder.join("service-state.json");
    let _ = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("create trusted data folder");
    apply_admin_only_dacl(&folder);
    let rule: Rule = Rule::new(
        "trusted",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Windows\System32\notepad.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let decision: String = serde_json::to_string(&rule).expect("serialize trusted rule");
    let text: String = format!("{{\"version\":2,\"rules\":[{decision}]}}");
    std::fs::write(state.as_path(), text.as_bytes()).expect("write trusted state file");
    let rules: Vec<Rule> = rules_from_state_file();
    let _ = std::fs::remove_dir_all(folder.as_path());
    assert_eq!(rules, vec![rule], "a trusted state file must be read");
}

/// What:
///     `state_file_in_untrusted_data_folder_is_ignored` proves a state file in a folder ordinary users
///     own decides nothing for removal.
/// Why:
///     An ordinary user's `service-state.json` must not become the kept decisions of removal.
#[test]
fn state_file_in_untrusted_data_folder_is_ignored() {
    let folder: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc");
    let state: PathBuf = folder.join("service-state.json");
    let _ = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("create untrusted data folder");
    let rule: Rule = Rule::new(
        "planted",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Windows\System32\notepad.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    let decision: String = serde_json::to_string(&rule).expect("serialize planted rule");
    let text: String = format!("{{\"version\":2,\"rules\":[{decision}]}}");
    std::fs::write(state.as_path(), text.as_bytes()).expect("plant state file");
    let rules: Vec<Rule> = rules_from_state_file();
    let _ = std::fs::remove_dir_all(folder.as_path());
    assert!(
        rules.is_empty(),
        "a state file in a data folder ordinary users own must be ignored, got {rules:?}"
    );
}

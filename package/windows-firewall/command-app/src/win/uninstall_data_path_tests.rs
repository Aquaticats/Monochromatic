//! What:
//!     Windows controls for removal's data folder trust and path sources,
//!     each in a folder of its own that it made and removes.
//! Why:
//!     A person can set ProgramData and LocalAppData in their own environment,
//!     and the real C:\ProgramData\wfwc may hold what the PC's owner decided.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Tests that use a disposable folder under C:\wfwc-review-tests.
//! ```

/// What:
///     `Path, PathBuf` name test folders and files as borrowed and owned paths.
/// Why:
///     Each control makes one folder of its own and removes it afterwards.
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
///     `super::data_folder_is_trusted` checks one named data folder's owner and rights.
/// Why:
///     The test passes its own folder so the real data folder is never read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolderIsTrusted } from './uninstall';
/// ```
use super::data_folder_is_trusted;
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
///     `super::rules_from_state_file` reads stored decisions from the named folder's state file.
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
///     `super::state_file_path_in` names the state file inside one given data folder.
/// Why:
///     Each test writes and reads the state file in its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateFilePathIn } from './uninstall';
/// ```
use super::state_file_path_in;
/// What:
///     `Action, Expiry, Rule, Target, WindowsPath` build the stored decision planted in a test folder.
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
///     build and apply the test DACL.
/// Why:
///     Each control gives its own folder the exact permissions it tests.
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
///     Applying a test DACL needs wide SDDL and path text.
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
///     `TEST_FOLDER_PARENT` holds every disposable folder these controls make.
/// Why:
///     No control ever touches the real ProgramData\wfwc folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_FOLDER_PARENT = 'C:\\wfwc-review-tests';
/// ```
const TEST_FOLDER_PARENT: &str = r"C:\wfwc-review-tests";

/// What:
///     `test_folder_path` returns one unique folder path for one control.
/// Why:
///     Two controls running at once must never share a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testFolderPath(name: string): string
/// ```
fn test_folder_path(name: &str) -> PathBuf {
    return PathBuf::from(format!(
        r"{TEST_FOLDER_PARENT}\{}-{name}",
        std::process::id()
    ));
}

/// What:
///     `make_test_folder` creates one unique folder for one control.
/// Why:
///     Each control starts with an empty folder of its own that it removes later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTestFolder(name: string): string
/// ```
fn make_test_folder(name: &str) -> PathBuf {
    let parent: PathBuf = PathBuf::from(TEST_FOLDER_PARENT);
    std::fs::create_dir_all(parent.as_path()).expect("create review parent");
    let folder: PathBuf = test_folder_path(name);
    let _ = std::fs::remove_dir_all(folder.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("create test folder");
    return folder;
}

/// What:
///     `run_environment_probe` runs the ignored child probe with one variable set in the child only.
/// Why:
///     Process variables are shared by every test in one test binary,
///     so the probe runs in a child process of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runEnvironmentProbe(marker: string, variable: string, bogus: string): boolean
/// ```
fn run_environment_probe(
    marker_value: &str,
    variable: &str,
    bogus: &Path,
) -> bool {
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    let status = std::process::Command::new(executable)
        .arg("--ignored")
        .arg("--nocapture")
        .arg("environment_probe_child")
        .env("WFWC_ENVIRONMENT_PROBE", marker_value)
        .env(variable, bogus.as_os_str())
        .status();
    return match status {
        Ok(finished) => finished.success(),
        Err(_) => false,
    };
}

/// What:
///     `environment_probe_child` is the child process that checks Windows' own folder paths.
/// Why:
///     It runs only when another test starts it with a planted process variable.
#[test]
#[ignore = "runs only as a child process started by the folder path tests"]
fn environment_probe_child() {
    let marker: String = std::env::var("WFWC_ENVIRONMENT_PROBE").unwrap_or_default();
    if marker == "program_data" {
        let derived: PathBuf = data_folder_path();
        assert_eq!(
            derived,
            PathBuf::from(r"C:\ProgramData\wfwc"),
            "removal must ask Windows for ProgramData, never take the process variable"
        );
        return;
    }
    if marker == "local_app_data" {
        let derived: Option<PathBuf> = crate::win::local_app_data_folder();
        let expected: Option<PathBuf> = wfwc_windows_access::local_app_data_folder().ok();
        assert_eq!(
            derived, expected,
            "the person's folder must come from Windows, never from the process variable"
        );
        return;
    }
    panic!("the environment probe needs a marker value");
}

/// What:
///     `data_folder_path_ignores_program_data_variable` proves a user-set variable cannot move removal's folder.
/// Why:
///     A person can set ProgramData for their own programs,
///     and raised removal must not follow it to a folder they own.
#[test]
fn data_folder_path_ignores_program_data_variable() {
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-program-data");
    assert!(
        run_environment_probe("program_data", "ProgramData", bogus.as_path()),
        "removal must ask Windows for ProgramData, never take the process variable"
    );
}

/// What:
///     `local_app_data_folder_ignores_local_app_data_variable` proves the person's folder comes from Windows.
/// Why:
///     A person can set LocalAppData in their own environment and removal deletes that person's wfwc folder.
#[test]
fn local_app_data_folder_ignores_local_app_data_variable() {
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-local-app-data");
    assert!(
        run_environment_probe("local_app_data", "LOCALAPPDATA", bogus.as_path()),
        "the person's folder must come from Windows, never from the process variable"
    );
}

/// What:
///     `apply_test_dacl` applies one SDDL security descriptor to one existing test path.
/// Why:
///     The controls give their own folder exact permissions without touching any real folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyTestDacl(path: string, sddl: string): void
/// ```
fn apply_test_dacl(
    path: &Path,
    sddl: &str,
) {
    let sddl_text: HSTRING = HSTRING::from(sddl);
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the SDDL text outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl_text.as_ptr()),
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
    let wide: HSTRING = HSTRING::from(path.as_os_str());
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
///     `apply_admin_only_dacl` gives one test folder the service's protected system-and-admin DACL.
/// Why:
///     The positive control needs a folder only trusted accounts can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAdminOnlyDacl(folder: string): void
/// ```
fn apply_admin_only_dacl(folder: &Path) {
    apply_test_dacl(folder, "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)");
}

/// What:
///     `state_file_in_trusted_data_folder_is_read` is the positive control for the trust check.
/// Why:
///     A check that always refuses would pass the attack test while real wfwc removal lost its answers.
#[test]
fn state_file_in_trusted_data_folder_is_read() {
    let folder: PathBuf = make_test_folder("state-trusted");
    apply_admin_only_dacl(&folder);
    let state: PathBuf = state_file_path_in(folder.as_path());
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
    let rules: Vec<Rule> = rules_from_state_file(folder.as_path());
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
    let folder: PathBuf = make_test_folder("state-untrusted");
    let state: PathBuf = state_file_path_in(folder.as_path());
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
    let rules: Vec<Rule> = rules_from_state_file(folder.as_path());
    let _ = std::fs::remove_dir_all(folder.as_path());
    assert!(
        rules.is_empty(),
        "a state file in a data folder ordinary users own must be ignored, got {rules:?}"
    );
}

/// What:
///     `admin_only_folder_accepts_only_trusted_accounts` proves the removal reads a protected trusted folder.
/// Why:
///     The positive control for the folder trust decision must not be lost while sharing one reader.
#[test]
fn admin_only_folder_accepts_only_trusted_accounts() {
    let folder: PathBuf = make_test_folder("admin-only-trusted");
    apply_admin_only_dacl(&folder);
    let trusted: bool = data_folder_is_trusted(folder.as_path());
    let _ = std::fs::remove_dir_all(folder.as_path());
    assert!(
        trusted,
        "a protected system-and-admin folder must be trusted"
    );
}

/// What:
///     `admin_only_folder_rejects_entries_windows_sets_on_the_root` proves the root entries never pass as a data folder.
/// Why:
///     Windows sets an app-package read entry and an inherit-only authenticated-users entry on C:\,
///     which the service accepts only above its program folder.
#[test]
fn admin_only_folder_rejects_entries_windows_sets_on_the_root() {
    let folder: PathBuf = make_test_folder("admin-only-root-entries");
    apply_test_dacl(
        folder.as_path(),
        "D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;;0x1000a1;;;S-1-15-3-65536-1888954469-739942743-1668119174-2468466756-4239452838-1296943325-355587736-700089176)(A;OICIIO;SDGXGWGR;;;AU)",
    );
    let trusted: bool = data_folder_is_trusted(folder.as_path());
    let _ = std::fs::remove_dir_all(folder.as_path());
    assert!(
        !trusted,
        "entries Windows sets above the program folder must never trust a data folder"
    );
}

/// What:
///     `admin_only_folder_rejects_a_file` proves a plain file at a data folder path is not a trusted folder.
/// Why:
///     The folder check requires a directory,
///     and the service's check must agree with removal's.
#[test]
fn admin_only_folder_rejects_a_file() {
    let parent: PathBuf = PathBuf::from(TEST_FOLDER_PARENT);
    std::fs::create_dir_all(parent.as_path()).expect("create review parent");
    let file: PathBuf = test_folder_path("admin-only-file");
    let _ = std::fs::remove_file(file.as_path());
    std::fs::write(file.as_path(), b"not a folder").expect("write test file");
    apply_admin_only_dacl(file.as_path());
    let trusted: bool = data_folder_is_trusted(file.as_path());
    let _ = std::fs::remove_file(file.as_path());
    assert!(!trusted, "a plain file must never be a trusted folder");
}

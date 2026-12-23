//! Controls for telling Windows itself apart from ordinary program files.

/// What:
///     `super::*` brings the classifier and its role values into this test file.
/// Why:
///     The controls call the one classifier every command and the service use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as windowsPrograms from './windows_programs.ts';
/// ```
use super::*;
/// What:
///     `crate::windows_path::WindowsPath` is the case-insensitive Windows path text.
/// Why:
///     The controls build the refused program paths Windows reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// System without any folder is Windows itself.
#[test]
fn system_alone_is_windows_itself() {
    assert_eq!(
        windows_program_role(&WindowsPath::new("System")),
        WindowsProgramRole::WindowsItself
    );
    assert_eq!(
        windows_program_role(&WindowsPath::new("SYSTEM")),
        WindowsProgramRole::WindowsItself
    );
    assert!(is_windows_itself(&WindowsPath::new("System")));
    assert!(is_never_asked_about(&WindowsPath::new("System")));
}

/// A real file called System or system.exe in a folder is an ordinary program.
#[test]
fn real_file_with_system_name_stays_ordinary() {
    for path in [
        r"C:\Tools\System",
        r"C:\Tools\system.exe",
        r"System.exe",
        r"C:\Windows\System",
    ] {
        assert_eq!(
            windows_program_role(&WindowsPath::new(path)),
            WindowsProgramRole::Ordinary,
            "{path} must stay ordinary"
        );
        assert!(!is_windows_itself(&WindowsPath::new(path)));
        assert!(!is_never_asked_about(&WindowsPath::new(path)));
    }
}

/// svchost.exe in any folder is the shared service host.
#[test]
fn svchost_is_the_shared_service_host() {
    let path: &str = r"C:\Windows\System32\svchost.exe";
    assert_eq!(
        windows_program_role(&WindowsPath::new(path)),
        WindowsProgramRole::SharedServiceHost
    );
    assert!(is_shared_service_host(&WindowsPath::new(path)));
    assert!(is_never_asked_about(&WindowsPath::new(path)));
    assert!(!is_windows_itself(&WindowsPath::new(path)));
}

/// An ordinary program is neither Windows itself nor a shared service host.
#[test]
fn ordinary_program_is_neither_special_role() {
    let path: &str = r"C:\Apps\ace.exe";
    assert_eq!(
        windows_program_role(&WindowsPath::new(path)),
        WindowsProgramRole::Ordinary
    );
    assert!(!is_shared_service_host(&WindowsPath::new(path)));
    assert!(!is_windows_itself(&WindowsPath::new(path)));
    assert!(!is_never_asked_about(&WindowsPath::new(path)));
    assert!(!is_shared_service_host(&WindowsPath::new("")));
}

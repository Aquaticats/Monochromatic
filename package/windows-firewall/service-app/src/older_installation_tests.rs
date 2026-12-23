//! Controls for detecting an older wfwc installation.

/// Everything in the file under test.
use super::*;

/// An old watch list alone marks an older installation.
#[test]
fn old_watch_list_is_detected() {
    let found: Option<OlderInstallation> = classify_older_installation(
        true,
        r"C:\ProgramData\wfwc\watches.json",
        None,
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("older watch list must be detected");
    assert_eq!(
        installed.watch_list.as_deref(),
        Some(r"C:\ProgramData\wfwc\watches.json")
    );
    assert!(installed.other_service_binary.is_none());
    let text: String = describe_older_installation(&installed);
    assert!(text.contains("watches.json"));
}

/// A wfwc service pointing at another program marks an older installation.
#[test]
fn other_service_program_is_detected() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r"C:\OldWfwc\wfwc-svc.exe"),
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("other service program must be detected");
    assert_eq!(
        installed.other_service_binary.as_deref(),
        Some(r"C:\OldWfwc\wfwc-svc.exe")
    );
    let text: String = describe_older_installation(&installed);
    assert!(text.contains(r"C:\OldWfwc\wfwc-svc.exe"));
}

/// The same service program in quotes,
/// another case or with arguments is the new one.
#[test]
fn same_service_program_is_not_older() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r#""c:\program files\WFWC\wfwc-svc.exe" --flag"#),
        r"\\?\C:\Program Files\wfwc\wfwc-svc.exe",
    );
    assert!(found.is_none());
}

/// Both old pieces found are reported together.
#[test]
fn watch_list_and_other_service_are_reported_together() {
    let found: Option<OlderInstallation> = classify_older_installation(
        true,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r"C:\OldWfwc\wfwc-svc.exe"),
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("both older pieces");
    assert!(installed.watch_list.is_some());
    assert!(installed.other_service_binary.is_some());
    let text: String = describe_older_installation(&installed);
    assert!(text.contains("watches.json"));
    assert!(text.contains(r"C:\OldWfwc\wfwc-svc.exe"));
}

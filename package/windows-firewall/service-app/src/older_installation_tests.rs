//! Controls for detecting an older wfwc installation.

/// What:
///     `super::*` brings the detection helpers of `older_installation.rs` into this test file,
///     private names included:
///     `classify_older_installation`,
///     `OlderInstallation`,
///     `has_new_service_dependencies`,
///     `service_program_path`,
///     `normalize_path` and `describe_older_installation`.
/// Why:
///     The controls feed watch-list and service facts to `classify_older_installation`
///     and check the detected older installation or the described problems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as olderInstallation from './older_installation.ts';
/// ```
use super::*;

/// An old watch list alone marks an older installation.
#[test]
fn old_watch_list_is_detected() {
    let found: Option<OlderInstallation> = classify_older_installation(
        true,
        r"C:\ProgramData\wfwc\watches.json",
        None,
        &[],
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
        &[],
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
        &["BFE".to_string(), "EventLog".to_string()],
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
        &[],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("both older pieces");
    assert!(installed.watch_list.is_some());
    assert!(installed.other_service_binary.is_some());
    let text: String = describe_older_installation(&installed);
    assert!(text.contains("watches.json"));
    assert!(text.contains(r"C:\OldWfwc\wfwc-svc.exe"));
}

/// An older service without a watch list is told apart by its missing dependencies.
#[test]
fn same_program_without_new_dependencies_is_older() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r#""C:\Program Files\wfwc\wfwc-svc.exe""#),
        &[],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation =
        found.expect("same program without new dependencies must be older");
    assert!(installed.watch_list.is_none());
    assert!(installed.other_service_binary.is_none());
    assert!(installed.service_without_new_dependencies);
    let text: String = describe_older_installation(&installed);
    assert!(text.contains("dependencies"), "text: {text}");
    assert!(text.contains("base filtering engine"), "text: {text}");
}

/// A new service with both dependencies and no old watch list is not older.
#[test]
fn new_service_without_watch_list_is_not_older() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r#""C:\Program Files\wfwc\wfwc-svc.exe""#),
        &["BFE".to_string(), "EventLog".to_string()],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    assert!(found.is_none());
}

/// Service dependency names compare without regard to letter case.
#[test]
fn dependency_names_ignore_case() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r#""C:\Program Files\wfwc\wfwc-svc.exe""#),
        &["bfe".to_string(), "eventlog".to_string()],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    assert!(found.is_none());
}

/// The service configuration buffer is aligned for a pointer-bearing structure.
#[test]
fn service_config_buffer_is_aligned_and_large_enough() {
    for needed in [0u32, 1, 7, 8, 9, 4095] {
        let words: usize = service_config_buffer_words(needed);
        let buffer: Vec<usize> = vec![0; words];
        assert!(buffer.len() * std::mem::size_of::<usize>() >= needed as usize);
        assert_eq!(buffer.as_ptr() as usize % std::mem::align_of::<usize>(), 0);
    }
}

/// A service pointing at another program is refused before takeover.
#[test]
fn other_service_program_is_refused_for_takeover() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r"C:\OldWfwc\other-app.exe"),
        &[],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("other service program must be detected");
    let problem: String = other_service_problem(&installed).expect("other program problem");
    assert!(problem.contains(r"C:\OldWfwc\other-app.exe"));
    assert!(problem.contains("which is not this program"));
}

/// An older wfwc in another folder still uses wfwc-svc.exe and is taken over.
#[test]
fn older_wfwc_in_another_folder_is_not_another_program() {
    let found: Option<OlderInstallation> = classify_older_installation(
        false,
        r"C:\ProgramData\wfwc\watches.json",
        Some(r"C:\OldWfwc\wfwc-svc.exe"),
        &[],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    let installed: OlderInstallation = found.expect("other service program must be detected");
    assert!(other_service_problem(&installed).is_none());
    let watches_only: Option<OlderInstallation> = classify_older_installation(
        true,
        r"C:\ProgramData\wfwc\watches.json",
        None,
        &[],
        r"C:\Program Files\wfwc\wfwc-svc.exe",
    );
    assert!(other_service_problem(&watches_only.expect("watch list")).is_none());
}

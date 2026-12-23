//! Controls for the plain sentence each failed-step reason becomes.

/// What:
///     `crate::takeover_failure_reason` holds the reason kinds and their sentences.
/// Why:
///     The controls check named files,
///     named programs and unforeseen Windows text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from './takeover_failure_reason.ts';
/// ```
use crate::takeover_failure_reason::TakeoverFailureReason;

/// An open file without a named program says closing the holder helps and names the file.
#[test]
fn open_file_without_a_program_names_the_file_and_the_action() {
    let reason: TakeoverFailureReason = TakeoverFailureReason::FileInUse {
        path: r"C:\Program Files\wfwc\wfwc.exe".to_string(),
        programs: Vec::new(),
    };
    assert_eq!(
        reason.person_text(),
        r"C:\Program Files\wfwc\wfwc.exe is open in another program. Close the program that has it open, then try again."
    );
}

/// A restart-manager named program appears in the open-file sentence.
#[test]
fn open_file_with_programs_names_them() {
    let one: TakeoverFailureReason = TakeoverFailureReason::FileInUse {
        path: r"C:\Program Files\wfwc\wfwc.exe".to_string(),
        programs: vec!["Notepad".to_string()],
    };
    assert_eq!(
        one.person_text(),
        r"C:\Program Files\wfwc\wfwc.exe is open in Notepad. Close Notepad, then try again."
    );
    let two: TakeoverFailureReason = TakeoverFailureReason::FileInUse {
        path: r"C:\Program Files\wfwc\wfwc.exe".to_string(),
        programs: vec!["Notepad".to_string(), "Word".to_string()],
    };
    assert_eq!(
        two.person_text(),
        r"C:\Program Files\wfwc\wfwc.exe is open in Notepad and Word. Close Notepad and Word, then try again."
    );
}

/// Service start,
/// shutdown and unforeseen failures each show their own sentence.
#[test]
fn other_reason_kinds_name_what_happened() {
    let service: TakeoverFailureReason = TakeoverFailureReason::ServiceStart {
        service: "wfwc".to_string(),
        message: "StartServiceW failed: Access is denied.".to_string(),
    };
    assert_eq!(
        service.person_text(),
        "The background service wfwc could not be started: StartServiceW failed: Access is denied."
    );
    assert_eq!(
        TakeoverFailureReason::Shutdown.person_text(),
        "Windows is shutting down, so taking over stopped at its saved step and nothing was put back."
    );
    assert_eq!(
        TakeoverFailureReason::Other {
            message: "cannot read C:\\Program Files\\wfwc\\wfwc-svc.exe: Access is denied."
                .to_string(),
        }
        .person_text(),
        "cannot read C:\\Program Files\\wfwc\\wfwc-svc.exe: Access is denied."
    );
}

//! Controls for writing a program command as a person can type it.

/// What:
///     `crate::screen::program_command::program_invocation` builds the command text.
/// Why:
///     The controls check quoting for paths with spaces and keeping paths without them plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programInvocation } from './program_command.ts';
/// ```
use super::program_command::program_invocation;

/// Paths without spaces stay plain and paths with spaces are quoted.
#[test]
fn program_invocation_quotes_only_paths_with_spaces() {
    assert_eq!(
        program_invocation(r"C:\wfwc-new\wfwc.exe", ""),
        r"C:\wfwc-new\wfwc.exe"
    );
    assert_eq!(
        program_invocation(r"C:\wfwc-new\wfwc.exe", "doctor"),
        r"C:\wfwc-new\wfwc.exe doctor"
    );
    assert_eq!(
        program_invocation(r"C:\wfwc new\wfwc.exe", ""),
        r#""C:\wfwc new\wfwc.exe""#
    );
    assert_eq!(
        program_invocation(r"C:\wfwc new\wfwc.exe", "--yes"),
        r#""C:\wfwc new\wfwc.exe" --yes"#
    );
}

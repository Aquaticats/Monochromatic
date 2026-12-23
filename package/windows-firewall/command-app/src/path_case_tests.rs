//! What:
//!     Controls for `path_case.rs`:
//!     a path with no drive root keeps its exact text.
//! Why:
//!     The command wrapper changes nothing it has no disk answer for on either platform.

/// What:
///     `super::disk_case_path` is the function under test.
/// Why:
///     The control calls the same wrapper every command screen calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskCasePath } from './path_case.ts';
/// ```
use super::disk_case_path;

/// What:
///     `disk_case_path_keeps_a_relative_path_unchanged` checks text with no drive root stays as typed.
/// Why:
///     Only a drive-letter path can have its components corrected from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(diskCasePath('relative\\app.exe')).toBe('relative\\app.exe');
/// ```
#[test]
fn disk_case_path_keeps_a_relative_path_unchanged() {
    let text: &str = r"relative\app.exe";
    assert_eq!(disk_case_path(text), text);
}

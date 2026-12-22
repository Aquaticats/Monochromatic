//! What:
//!  Replaces one disposable root path with the fixture marker.
//! Why:
//!  Captured output and problem sentences quote the fixture root.

/// What:
///  Imports `Path` for the borrowed disposable root.
///  The sibling `&str` cannot join or spell native paths without lossy
///  conversion;
///  `Path` names the root both in output and in file paths.
/// Why:
///  The helper takes the root as a native path and replaces its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root: string = process.cwd();
/// ```
use std::path::Path;

/// What:
///  `normalize_root` replaces a disposable root path with the fixture marker.
///  `&Path` borrows the root because only its text is replaced.
/// Why:
///  Captured diagnostics quote the disposable fixture root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(workRoot).join('<work-root>')
/// ```
pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    // `to_string_lossy` spells the root as it appears in output.
    let root_text: String = root.to_string_lossy().into_owned();
    // `replace` substitutes the documented fixture marker.
    return text.replace(root_text.as_str(), "<work-root>");
}

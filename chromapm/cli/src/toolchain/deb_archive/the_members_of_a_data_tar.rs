//! What:
//! The path a `data.tar` member names and the target of a link member,
//! each refused when it is empty,
//! absolute or leaves the archive root.
//! Why:
//! Every member is judged and refused,
//! even one that is not the program the install extracts,
//! because a member escaping the version directory could reach a file outside it when another program follows it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function memberPath(raw: Uint8Array): string
//! function checkLinkTarget(linkPath: string, target: Path): void
//! ```

/// Imports `Component` and `Path` from `std::path`,
/// the borrowed path and the parts a link target is judged by.
use std::path::{
    Component,
    Path,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The member path spelled by `raw`,
/// after refusing an empty,
/// absolute or `..` path,
/// and dropping `.` and empty segments.
/// Why:
/// A member whose path leaves the archive root must be refused,
/// even when it is not the program the install extracts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberPath(raw: Uint8Array): string
/// ```
pub(super) fn member_path(raw: &[u8]) -> Result<String, ToolchainError> {
    if raw.is_empty() {
        return Err(ToolchainError::failure(
            "data.tar holds a member with an empty path",
        ));
    }
    if raw[0] == b'/' {
        let shown_raw: String = String::from_utf8_lossy(raw).to_string();
        return Err(ToolchainError::failure(format!(
            "data.tar holds the absolute path {}, which is refused",
            shown_in_a_sentence(Path::new(&shown_raw))
        )));
    }
    let mut parts: Vec<String> = Vec::new();
    for segment in raw.split(|byte| return *byte == b'/') {
        if segment.is_empty() || segment == b"." {
            continue;
        }
        if segment == b".." {
            let shown_raw: String = String::from_utf8_lossy(raw).to_string();
            return Err(ToolchainError::failure(format!(
                "data.tar holds the path {}, which leaves the version directory",
                shown_in_a_sentence(Path::new(&shown_raw))
            )));
        }
        let Ok(text) = std::str::from_utf8(segment) else {
            return Err(ToolchainError::failure(
                "data.tar holds a member name that is not UTF-8",
            ));
        };
        parts.push(text.to_string());
    }
    return Ok(parts.join("/"));
}

/// What:
/// Checks that a link target stays inside the archive root.
/// Why:
/// A symbolic or hard link pointing at an absolute path or a `..` segment could reach a file outside the version
/// directory when another program follows it;
/// the route writes only the named program,
/// but every member is still judged and refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkLinkTarget(linkPath: string, target: Path): void
/// ```
pub(super) fn check_link_target(
    link_path: &str,
    target: &Path,
) -> Result<(), ToolchainError> {
    if target.as_os_str().is_empty() {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} is a link with no target",
            shown_in_a_sentence(Path::new(link_path))
        )));
    }
    if target.is_absolute() {
        return Err(ToolchainError::failure(format!(
            "data.tar member {} links to the absolute path {}, which is refused",
            shown_in_a_sentence(Path::new(link_path)),
            shown_in_a_sentence(target)
        )));
    }
    for component in target.components() {
        if matches!(component, Component::ParentDir) {
            return Err(ToolchainError::failure(format!(
                "data.tar member {} links to {}, which leaves the version directory",
                shown_in_a_sentence(Path::new(link_path)),
                shown_in_a_sentence(target)
            )));
        }
    }
    return Ok(());
}

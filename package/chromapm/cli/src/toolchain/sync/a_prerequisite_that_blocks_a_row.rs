//! What:
//! The unavailable distribution row that blocks a tool through a prerequisite its installer does not check.
//! Why:
//! `node` is a prerequisite of `pnpm` and of the `pnpm` route,
//! which neither installer checks itself;
//! direct `pnpm` and `uv` prerequisites stay with the installers that already refuse them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function blockedPrerequisite(tool: LockedTool, unavailable: string[]): string | undefined
//! ```

/// Imports the locked tool the sync installs,
/// and the route that is never replaced by an older version.
use super::super::model::{
    LockedTool,
    Route,
};

/// What:
/// The unavailable distribution row that blocks `tool` through a prerequisite its installer does not check.
/// Why:
/// `node` is a prerequisite of `pnpm` and of the `pnpm` route,
/// which neither installer checks itself;
/// direct `pnpm` and `uv` prerequisites stay with the installers that already refuse them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockedPrerequisite(tool: LockedTool, unavailable: string[]): string | undefined
/// ```
pub(super) fn blocked_prerequisite<'a>(
    tool: &LockedTool,
    unavailable: &'a [String],
) -> Option<&'a str> {
    let needs_node: bool =
        tool.declaration.id == "pnpm" || matches!(tool.declaration.route, Route::Pnpm);
    if !needs_node {
        return None;
    }
    for id in unavailable {
        if id == "node" {
            return Some(id.as_str());
        }
    }
    return None;
}

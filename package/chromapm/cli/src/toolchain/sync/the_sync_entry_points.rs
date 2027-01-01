//! What:
//! The public sync entry point,
//! the full sync.
//! Why:
//! Keeping it beside the sync file keeps that file under the line limit.

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the sync functions.
use super::the_sync_itself::sync_tools_with_background;
/// Imports `SyncReport` from `what_the_sync_did`.
use super::what_the_sync_did::SyncReport;

/// What:
/// Syncs the tools of `ctx.tools`,
/// or only those whose ids are in `only`,
/// in install order.
/// Why:
/// `update` calls it with `only` set to install just the npm and PyPI tools its lookups need;
/// `install` calls it with `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function syncTools(ctx: Context, only?: string[]): SyncReport
/// ```
pub fn sync_tools(
    supplied: &Context,
    only: Option<&[String]>,
) -> SyncReport {
    return sync_tools_with_background(supplied, only, None);
}

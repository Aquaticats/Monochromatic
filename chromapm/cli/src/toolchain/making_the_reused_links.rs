//! What:
//! The launchers and links the reused tools get from the account's default toolchain store.
//! Why:
//! The ordinary sync runs only the tools the account lacks,
//! so the reused tools still need their postinstall links and exposure links made from the second scope,
//! while every write stays in the scope the command was given.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // making-the-reused-links.ts
//! export function makeTheReusedLinks(ctx: Context, reused: ReusedAccount, report: SyncReport): void;
//! ```

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports the link phase that writes launchers,
/// postinstall links and exposure links.
use super::links_and_launchers::across_the_links_and_the_launchers;
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports the report the link phase fills.
use super::sync::SyncReport;
/// Imports the account data the reuse decision built.
use super::the_accounts_installed_tools::ReusedAccount;
/// Imports the account-folder access counter for a test build.
#[cfg(test)]
use super::the_accounts_installed_tools::account_folder_was_read;

/// What:
/// The scope the link phase runs in:
/// the account's store and home for finding programs,
/// and the ordinary scope's destinations for every write.
/// Why:
/// Existing link,
/// exposure and launcher functions already take a scope,
/// so this value makes them find the account's programs and write only into the given data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkScope(own: Scope, account: Scope): Scope {
///   return { ...account, root: own.root, lockFile: own.lockFile, exposureDir: own.exposureDir, launcherDir: own.launcherDir, linkDir: own.linkDir, stateDir: own.stateDir, kind: own.kind, systemTools: own.systemTools };
/// }
/// ```
fn a_scope_that_finds_in_the_account_and_writes_in_the_own_scope(
    own: &Scope,
    account: &Scope,
) -> Scope {
    let mut scope: Scope = account.clone();
    scope.compile_on_this_computer = own.compile_on_this_computer;
    scope.kind = own.kind;
    scope.system_tools = own.system_tools.clone();
    scope.root = own.root.clone();
    scope.plan_file = own.plan_file.clone();
    scope.lock_file = own.lock_file.clone();
    scope.guard_file = own.guard_file.clone();
    scope.exposure_dir = own.exposure_dir.clone();
    scope.exposure_dir_relative = own.exposure_dir_relative.clone();
    scope.tool_env_file = own.tool_env_file.clone();
    scope.link_dir = own.link_dir.clone();
    scope.launcher_dir = own.launcher_dir.clone();
    scope.state_dir = own.state_dir.clone();
    return scope;
}

/// What:
/// Makes every reused tool's launchers and links from the account's store
/// and records the reuse lines in `report`.
/// Why:
/// The ordinary sync runs only the tools the account lacks,
/// so the reused tools still need their postinstall links and exposure links from the second scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function makeTheReusedLinks(ctx: Context, reused: ReusedAccount, report: SyncReport): void
/// ```
pub(super) fn make_the_reused_links(
    ctx: &Context,
    reused: &ReusedAccount,
    report: &mut SyncReport,
) {
    report.unchanged.extend(reused.ids.clone());
    report.reused_account.extend(reused.ids.clone());
    let mut rows: Vec<&LockedTool> = Vec::new();
    for tool in ctx.tools {
        if reused.ids.contains(&tool.declaration.id) {
            rows.push(tool);
        }
    }
    if rows.is_empty() {
        return;
    }
    let link_scope: Scope =
        a_scope_that_finds_in_the_account_and_writes_in_the_own_scope(ctx.scope, &reused.scope);
    let link_ctx: Context = Context {
        scope: &link_scope,
        env: &reused.env,
        runner: ctx.runner,
        http: ctx.http,
        host: ctx.host,
        tools: ctx.tools,
    };
    #[cfg(test)]
    account_folder_was_read();
    let phase = across_the_links_and_the_launchers(&link_ctx, &rows);
    report.retired_links.extend(phase.retired_links);
    report
        .removed_exposure_links
        .extend(phase.removed_exposure_links);
    report.exposure_links_left.extend(phase.exposure_links_left);
    report.retired_launchers.extend(phase.retired_launchers);
    report.warnings.extend(phase.warnings);
    report.failed.extend(phase.failed);
    return;
}

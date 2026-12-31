//! What:
//! The tools the account already has in its default toolchain store,
//! which a frozen install into another data folder reuses read-only.
//! Why:
//! An empty or wrong data folder must not download a tool the account already has,
//! and the account's folders must stay untouched.
//! The one decision reads the account's password-recorded home,
//! builds a second scope and environment for it,
//! and asks that scope with the existing observers which locked tools it already has complete.
//! No route,
//! observer or layout function learns about the reuse.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-accounts-installed-tools.ts
//! export type ReusedAccount = { env: EnvMap; scope: Scope; ids: string[] };
//! export function theAccountsReusedTools(ctx: Context, rows: LockedTool[]): ReusedAccount | undefined;
//! ```

/// Imports `RefCell` from `std::cell`,
/// the interior mutability a control uses to set one thread's account home.
#[cfg(test)]
use std::cell::RefCell;
/// Imports the operating-system text types,
/// because `PATH` keeps bytes the text map cannot hold.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `winning_root` from `super::across_roots`.
use super::across_roots::winning_root;
/// Imports `is_repository_published` from `super::cargo_installs`.
use super::cargo_installs::is_repository_published;
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports what this module uses from `super::layout`.
use super::layout::{
    applies_to_family,
    tool_install_dir,
};
/// Imports what this module uses from `super::model`.
use super::model::{
    LockedTool,
    Route,
};
/// Imports the observer and comparison this decision asks with existing code.
use super::observe::{
    observe_tool,
    satisfies_lock,
};
/// Imports the finished-archive question.
use super::published_archive::{
    first_bin_of_tool,
    is_finished,
};
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
    repo_scope,
};
/// Imports the order the lock's tools are visited in.
use super::sync::sync_order;
/// Imports the question whether a finished copy lost a recorded program.
use super::the_programs_a_finished_install_recorded::a_recorded_program_is_missing;

/// What:
/// The account home this test thread hands to the reuse decision.
/// Why:
/// A fixture's account lives in a disposable folder,
/// and no test reads the real account's password record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTestAccountHome = { value: undefined as string | undefined };
/// ```
#[cfg(test)]
thread_local! {
    /// The account home for this test thread,
    /// when one is set.
    static THE_TEST_ACCOUNT_HOME: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// What:
/// How many times one test thread read the account's toolchain folders.
/// Why:
/// The ordinary case,
/// where the data folder already is the account's default store,
/// must add no file access there,
/// and a control counts that rather than guessing from the tree's unchanged bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountFolderReads = { count: 0 };
/// ```
#[cfg(test)]
thread_local! {
    /// The account-folder reads on this thread.
    static ACCOUNT_FOLDER_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
/// Counts one read of the account's toolchain folders.
/// Why:
/// A control compares the count around a run and expects none in the ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accountFolderWasRead(): void { accountFolderReads.count++; }
/// ```
#[cfg(test)]
pub(super) fn account_folder_was_read() {
    ACCOUNT_FOLDER_READS.with(|cell| {
        cell.set(cell.get() + 1);
    });
}

/// What:
/// Runs `work` and answers with how many account-folder reads it made.
/// Why:
/// The ordinary-case control counts file access and programs in one run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countingAccountFolderReads<T>(work: () => T): [T, number]
/// ```
#[cfg(test)]
pub(super) fn counting_account_folder_reads<T>(work: impl FnOnce() -> T) -> (T, usize) {
    ACCOUNT_FOLDER_READS.with(|cell| {
        cell.set(0);
    });
    let value: T = work();
    let count: usize = ACCOUNT_FOLDER_READS.with(|cell| return cell.get());
    return (value, count);
}

/// What:
/// The release of a test's account home,
/// which puts the thread back to the process's real answer.
/// Why:
/// A failed assertion must not leave another test with this test's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AccountHomeGuard { [Symbol.dispose]() { THE_TEST_ACCOUNT_HOME.value = undefined; } }
/// ```
#[cfg(test)]
pub(super) struct AccountHomeGuard;

/// The release of a test's account home.
#[cfg(test)]
impl Drop for AccountHomeGuard {
    /// What:
    /// Clears this thread's test account home.
    /// Why:
    /// The drop runs when the test ends normally or by panic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { THE_TEST_ACCOUNT_HOME.value = undefined; }
    /// ```
    fn drop(&mut self) {
        THE_TEST_ACCOUNT_HOME.with(|cell| {
            cell.borrow_mut().take();
        });
    }
}

/// What:
/// Runs `work` with `account_home` as this test thread's account home.
/// Why:
/// A fixture points the reuse decision at disposable folders without reading the real account's password record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usingAccountHome<T>(accountHome: string, work: () => T): T
/// ```
#[cfg(test)]
pub(super) fn using_account_home<T>(
    account_home: &Path,
    work: impl FnOnce() -> T,
) -> T {
    THE_TEST_ACCOUNT_HOME.with(|cell| {
        cell.borrow_mut().replace(account_home.to_path_buf());
    });
    let _guard: AccountHomeGuard = AccountHomeGuard;
    return work();
}

/// What:
/// The account home the reuse decision asks for.
/// Why:
/// A shipped build reads the password database once,
/// while a test build reads only the folder its own control set,
/// so no test finds a real-account tool by accident (issue 7386).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accountHomeForReuse(): string | undefined
/// ```
fn account_home_for_reuse() -> Option<PathBuf> {
    #[cfg(test)]
    {
        return THE_TEST_ACCOUNT_HOME.with(|cell| return cell.borrow().clone());
    }
    #[cfg(all(not(test), feature = "test-seams"))]
    {
        return std::env::var_os("CHROMAPM_TEST_ACCOUNT_HOME")
            .filter(|value| return !value.is_empty())
            .map(PathBuf::from);
    }
    #[cfg(all(not(test), not(feature = "test-seams")))]
    return crate::privileges::account_home();
}

/// What:
/// The default toolchain store of `kind` under `account_home`.
/// Why:
/// A scope whose own store already is this folder reads no second scope and starts no extra program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultStore = (accountHome: string, kind: ScopeKind): string =>
///   join(accountHome, '.local/share/monochromatic-dev', kind === 'repo' ? 'toolchain' : 'toolchain-global');
/// ```
fn default_store_of(
    account_home: &Path,
    kind: ScopeKind,
) -> PathBuf {
    let base: PathBuf = account_home
        .join(".local")
        .join("share")
        .join("monochromatic-dev");
    return match kind {
        ScopeKind::Repo => base.join("toolchain"),
        ScopeKind::Global => base.join("toolchain-global"),
    };
}

/// What:
/// An environment as if the command had run with the account's home and without the XDG or manager-override variables.
/// Why:
/// The scope's environment names the empty or wrong data folder,
/// while the account's tools and manager homes hang off the home its password record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accountEnvironment(env: EnvMap, accountHome: string): EnvMap {
///   const pairs = [...env.all()].filter(([name]) => name !== 'HOME' && name !== 'PATH' && !name.startsWith('XDG_') && !MANAGER_OVERRIDES.includes(name));
///   return EnvMap.fromOsPairs([...pairs, ['HOME', accountHome], ['PATH', env.pathVariable()]]);
/// }
/// ```
fn account_environment(
    env: &EnvMap,
    account_home: &Path,
) -> EnvMap {
    let mut pairs: Vec<(OsString, OsString)> = Vec::new();
    for (name, value) in env.all() {
        let is_manager_override: bool = matches!(
            name.as_str(),
            "CARGO_HOME" | "RUSTUP_HOME" | "PNPM_HOME" | "UV_TOOL_DIR" | "UV_TOOL_BIN_DIR"
        );
        if name == "HOME" || name == "PATH" || name.starts_with("XDG_") || is_manager_override {
            continue;
        }
        pairs.push((OsString::from(name), OsString::from(value)));
    }
    if let Some(path) = env.path_variable() {
        pairs.push((OsString::from("PATH"), path));
    }
    pairs.push((
        OsString::from("HOME"),
        account_home.as_os_str().to_os_string(),
    ));
    let mut borrowed: Vec<(&OsStr, &OsStr)> = Vec::with_capacity(pairs.len());
    for (name, value) in &pairs {
        borrowed.push((name.as_os_str(), value.as_os_str()));
    }
    return EnvMap::from_os_pairs(&borrowed);
}

/// What:
/// Whether every declared bin of a cargo-binstall tool is executable in `ctx`'s store.
/// Why:
/// The cargo record proves the crate finished,
/// while a copy that lost its program is broken and must count as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyDeclaredBinFound(ctx: Context, tool: LockedTool): boolean
/// ```
fn every_declared_bin_found(
    ctx: &Context,
    tool: &LockedTool,
) -> bool {
    for name in &tool.declaration.bins {
        let primary: &str = super::system_packages::primary(tool, name);
        if ctx.find_bin_of_in(tool, primary, &[], None).is_none() {
            return false;
        }
    }
    return true;
}

/// What:
/// Whether `ctx`'s store holds a complete copy of `tool` at the locked version.
/// Why:
/// The decision asks this of the account's second scope and of the scope's own store
/// with the same existing observers and completion rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFinishedCopyHoldsTheLock(ctx: Context, tool: LockedTool): boolean {
///   const observed = observeTool(ctx, tool);
///   if (observed === undefined || !satisfiesLock(tool, observed)) return false;
///   if (tool.route === 'archive' || tool.route === 'deb') {
///     const root = isRepositoryPublished(tool) ? winningRoot(ctx.scope, tool) : ctx.scope.toolchainRoot;
///     const dir = toolInstallDir(root, tool.id, observed);
///     return isFinished(dir, firstBinOfTool(tool)) && aRecordedProgramIsMissing(dir) === undefined;
///   }
///   if (tool.route === 'cargo-binstall') return everyDeclaredBinFound(ctx, tool);
///   return true;
/// }
/// ```
fn a_finished_copy_holds_the_lock(
    ctx: &Context,
    tool: &LockedTool,
) -> bool {
    let observed: String = match observe_tool(ctx, tool) {
        Ok(Some(version)) => version,
        Ok(None) | Err(_) => return false,
    };
    if !satisfies_lock(tool, &observed) {
        return false;
    }
    return match tool.declaration.route {
        Route::Archive | Route::Deb => {
            let root: PathBuf = if is_repository_published(tool) {
                winning_root(ctx.scope, tool)
            } else {
                ctx.scope.toolchain_root.clone()
            };
            let Ok(directory) = tool_install_dir(&root, &tool.declaration.id, &observed) else {
                return false;
            };
            return is_finished(&directory, first_bin_of_tool(tool))
                && a_recorded_program_is_missing(&directory).is_none();
        }
        Route::CargoBinstall => return every_declared_bin_found(ctx, tool),
        _ => true,
    };
}

/// What:
/// Whether `ctx`'s store already holds every row complete at its locked version.
/// Why:
/// A scope whose own store is already whole needs no second scope and no reuse decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeHoldsEveryRow(ctx: Context, rows: LockedTool[]): boolean
/// ```
fn scope_holds_every_row(
    ctx: &Context,
    rows: &[&LockedTool],
) -> bool {
    for tool in rows {
        if !a_finished_copy_holds_the_lock(ctx, tool) {
            return false;
        }
    }
    return true;
}

/// What:
/// The account scope and environment the reuse decision built,
/// and the tool ids it found there complete at their locked versions.
/// Why:
/// One value carries the second scope and environment to the link phase,
/// where the existing context search falls back to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReusedAccount = { env: EnvMap; scope: Scope; ids: string[] };
/// ```
pub(super) struct ReusedAccount {
    /// The account environment without the XDG overrides.
    pub(super) env: EnvMap,
    /// The scope built from that environment.
    pub(super) scope: Scope,
    /// The tool ids the account's store holds complete at their locked versions.
    pub(super) ids: Vec<String>,
}

/// What:
/// Asks the account's default store which locked rows it holds complete,
/// and returns that second scope only when something was reused.
/// Why:
/// An ordinary data folder returns before building any second scope,
/// and a second store whose own data folder holds every row also returns without reading further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theAccountsReusedTools(ctx: Context): ReusedAccount | undefined
/// ```
pub(super) fn the_accounts_reused_tools(ctx: &Context) -> Option<ReusedAccount> {
    let account_home: PathBuf = account_home_for_reuse()?;
    if ctx.scope.toolchain_root == default_store_of(&account_home, ctx.scope.kind) {
        return None;
    }
    let mut rows: Vec<&LockedTool> = Vec::new();
    for tool in sync_order(ctx.tools) {
        if applies_to_family(&tool.declaration.os, ctx.host.family) {
            rows.push(tool);
        }
    }
    if scope_holds_every_row(ctx, &rows) {
        return None;
    }
    let account_env: EnvMap = account_environment(ctx.env, &account_home);
    let account_scope: Scope = match ctx.scope.kind {
        ScopeKind::Repo => repo_scope(&ctx.scope.root, &account_env),
        ScopeKind::Global => global_scope(&account_env),
    }
    .ok()?;
    let account_ctx: Context = Context {
        scope: &account_scope,
        env: &account_env,
        runner: ctx.runner,
        http: ctx.http,
        host: ctx.host,
        tools: ctx.tools,
    };
    let mut ids: Vec<String> = Vec::new();
    for tool in rows {
        if ctx.scope.system_tools.contains_key(&tool.declaration.id) {
            continue;
        }
        if tool.declaration.route == Route::RustupComponents {
            continue;
        }
        #[cfg(test)]
        account_folder_was_read();
        if a_finished_copy_holds_the_lock(&account_ctx, tool) {
            ids.push(tool.declaration.id.clone());
        }
    }
    if ids.is_empty() {
        return None;
    }
    return Some(ReusedAccount {
        env: account_env,
        scope: account_scope,
        ids,
    });
}

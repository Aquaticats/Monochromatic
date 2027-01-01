//! Execute a parsed command in the project or user scope.
//! Clap has already resolved aliases by the time dispatch runs.

/// Arguments accepted for the selected command.
use clap::ArgMatches;
/// Imports the borrowed and owned path types the scope finder and home lookup use.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`,
/// the failure type a scope finder returns when no checkout is found.
use super::error::ToolchainError;
/// Imports the offer and variable reader of the module that names the tool.
use super::offering_to_every_shell::{
    offer_when_a_person_uses_a_command,
    variable_in,
};
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    PLAN_FILE_NAME,
    Scope,
    home_dir,
    repo_scope,
    resolve_scope,
};
/// Imports the folder list finder from `super::the_folders_a_checkout_adds_to_path`,
/// which finds a downloaded checkout that has only a list and no plan.
use super::the_folders_a_checkout_adds_to_path::reading_a_list_that_is_there::find_checkout_holding_a_list;

/// Expose the parser alongside its handlers for callers that need help or parsing alone.
pub use super::verb_grammar::build_command;

/// The `allow` and `forbid` verbs.
mod the_allow_and_forbid_verbs;
/// The `bin` verb.
mod the_bin_verb;
/// The `cache-folders` verb.
mod the_cache_folders_verb;
/// The `catalog-specifiers` verb.
mod the_catalog_specifiers_verb;
/// The `doctor` verb.
mod the_doctor_verb;
/// The `fetch` verb.
mod the_fetch_verb;
/// The `forget` verb.
mod the_forget_verb;
/// The `init` verb.
mod the_init_verb;
/// The `install` verb.
mod the_install_verb;
/// The `leaves-out` verb.
mod the_leaves_out_verb;
/// The `list` verb.
mod the_list_verb;
/// The `package-links` verb.
mod the_package_links_verb;
/// The `setup` verb,
/// which writes the two units that start the cleanup pass,
/// and the retirement of what an earlier release wrote at names carrying no store word.
mod the_service_install_verb;
/// The `update` and `outdated` verbs.
mod the_update_and_outdated_verbs;
/// The `use` verb.
mod the_use_verb;
/// The `store status` verb.
mod the_verify_archive_verb;
/// The words every verb prints,
/// and the directory the root search starts in.
mod what_every_verb_prints;

/// Imports the `allow` and `forbid` verbs.
use self::the_allow_and_forbid_verbs::{
    allow_verb,
    forbid_verb,
    scope_where_the_hook_stands,
};
/// Imports the `bin` verb.
use self::the_bin_verb::bin_verb;
/// Imports the `catalog-specifiers` verb.
use self::the_catalog_specifiers_verb::catalog_specifiers_verb;
/// Imports the `doctor` verb.
use self::the_doctor_verb::doctor_verb;
/// Imports the `fetch` verb.
use self::the_fetch_verb::fetch_verb;
/// Imports the `forget` verb.
use self::the_forget_verb::forget_verb;
/// Imports the `init` verb.
use self::the_init_verb::init_verb;
/// Imports the `install` verb.
use self::the_install_verb::install_verb;
/// Imports the `leaves-out` verb.
use self::the_leaves_out_verb::leaves_out_verb;
/// Imports the `list` verb.
use self::the_list_verb::list_verb;
/// Imports the `package-links` verb.
use self::the_package_links_verb::package_links_verb;
/// Imports the `setup` verb.
use self::the_service_install_verb::service_install_verb;
/// Imports the `update` and `outdated` verbs.
use self::the_update_and_outdated_verbs::update_verbs;
/// Imports the `use` verb.
use self::the_use_verb::use_verb;
/// Imports the `store status` verb.
use self::the_verify_archive_verb::verify_archive_verb;
/// Re-exports the warning lines a command prints on standard error.
pub use self::what_every_verb_prints::older_lock_warning_lines;
/// Imports the one error printer every verb answers with,
/// and the starting directory.
use self::what_every_verb_prints::{
    report,
    start_directory,
};

/// What:
/// Resolves the scope a command works in,
/// finding `allow` and `forbid`'s checkout from the current folder upward by its folders list.
/// Why:
/// A downloaded project may bring only `.chromapm/environment.list` and no plan,
/// so those two verbs find their checkout the way the shell hook does rather than requiring a plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveScopeForVerb(name: string, global: boolean, start: string, env: EnvMap): Scope {
///   if (!global && (name === 'allow' || name === 'forbid')) return repoScope(findCheckoutHoldingAList(start), env)
///   return resolveScope(global, start, env)
/// }
/// ```
fn resolve_scope_for_verb(
    name: &str,
    global: bool,
    start: &Path,
    env: &EnvMap,
) -> Result<Scope, ToolchainError> {
    if !global && (name == "allow" || name == "forbid") {
        let root = find_checkout_holding_a_list(start)?;
        return repo_scope(&root, env);
    }
    return resolve_scope(global, start, env);
}

/// Resolve the scope once for each command that reads the plan or the store.
/// Scope failures must precede any writes.
pub fn dispatch(
    name: &str,
    matches: &ArgMatches,
) -> Option<i32> {
    if name == "cache-folders" {
        return Some(self::the_cache_folders_verb::cache_folders_verb(matches));
    }
    let mut env: EnvMap = EnvMap::from_process();
    if let Some(home) = crate::privileges::dropped_sudo_caller_home() {
        env = env.with("HOME", &home);
    }
    if name == "init" {
        return Some(init_verb(matches, &env));
    }
    if name == "catalog-specifiers" {
        return Some(catalog_specifiers_verb(matches));
    }
    if name == "leaves-out" {
        return Some(leaves_out_verb(matches));
    }
    if name == "package-links" {
        return Some(package_links_verb(matches));
    }
    if name == "fetch" {
        return Some(fetch_verb(matches, &env));
    }
    let home: PathBuf = match home_dir(&env) {
        Ok(found) => found,
        Err(error) => return Some(report(&error)),
    };
    let variable = variable_in(&env);
    offer_when_a_person_uses_a_command(name, &home, &variable);
    if name == "doctor" {
        return Some(doctor_verb(&home, &env));
    }
    if name == "forget" {
        return Some(forget_verb(matches, &home, &env));
    }
    let global: bool = matches.get_flag("global");
    let folder_word: Option<&String> = if name == "install" || name == "add" {
        matches.get_one::<String>("folder")
    } else {
        None
    };
    // What: `fs::canonicalize` answers the folder's absolute path with every link and `..` resolved,
    //  and fails when there is no such folder;
    //  `join` with an absolute word keeps that word.
    // Why: the links and launchers carry this path,
    //  so a relative word gives the same ones as an install started inside the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = fs.realpathSync(path.resolve(startDirectory(), folder))
    // ```
    let resolved: Result<Scope, ToolchainError> = if let Some(folder) = folder_word {
        match std::fs::canonicalize(start_directory().join(folder)) {
            Err(_) => Err(ToolchainError::config(format!(
                "chromapm {name}: the folder {folder} does not exist"
            ))),
            Ok(path) if !path.join(PLAN_FILE_NAME).is_file() => Err(ToolchainError::config(
                format!("chromapm {name}: the folder {folder} has no {PLAN_FILE_NAME}"),
            )),
            Ok(path) => repo_scope(&path, &env),
        }
    } else {
        resolve_scope_for_verb(name, global, &start_directory(), &env)
    };
    let scope: Scope = match resolved {
        Ok(found) => found,
        Err(error) => return Some(report(&error)),
    };
    return match name {
        "install" | "add" => Some(install_verb(matches, &scope, &env)),
        "update" | "outdated" => Some(update_verbs(name, matches, &scope, &env)),
        "status" => Some(verify_archive_verb(matches, &scope)),
        "list" => Some(list_verb(&scope, &env)),
        "use" => Some(use_verb(matches, &scope, &env)),
        "bin" => Some(bin_verb(matches, &scope, &env)),
        "allow" => Some(allow_verb(
            matches,
            &scope_where_the_hook_stands(&scope),
            &env,
        )),
        "forbid" => Some(forbid_verb(
            matches,
            &scope_where_the_hook_stands(&scope),
            &env,
        )),
        "setup" => Some(service_install_verb(matches, &scope, &env)),
        _ => None,
    };
}
